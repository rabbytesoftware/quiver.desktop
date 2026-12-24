use super::device_id::device_id;
use super::{ConnectionManager, LOCAL};
use crate::remote::{check_remote_health, pair, RemoteConnection};
use crate::types::{ConnectionConfig, QuiverConnection as _};
use crate::{Error, Result};

const DEVICE_LABEL: &str = "Quiver Desktop";

impl ConnectionManager {
    pub async fn check_remote_health(
        &self,
        url: &str,
    ) -> Result<String> {
        check_remote_health(url, &self.https_only).await
    }

    pub async fn add_connection(
        &self,
        name: String,
        url: String,
        code: String,
    ) -> Result<ConnectionConfig> {
        let device_id = device_id(self.deps.settings.as_ref())?;
        let (url, token) = pair(&url, &self.https_only, &code, &device_id, DEVICE_LABEL).await?;
        let id = uuid::Uuid::new_v4().to_string();
        let conn =
            RemoteConnection::new(id.clone(), name, url, token.clone(), self.book_for(&id)).await?;
        let config = conn.config().clone();

        self.deps.secrets.set(&id, &token)?;

        self.remotes.change(|configs| {
            configs.push(config.clone());
            Ok(())
        })?;

        self.emit_connection_changed().await;
        Ok(config)
    }

    pub async fn remove_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        if id == LOCAL {
            return Err(Error::CannotRemoveLocal);
        }
        self.remotes.change(|configs| {
            configs.retain(|c| c.id != id);
            Ok(())
        })?;
        let _ = self.deps.secrets.delete(id);
        self.emit_connection_changed().await;
        Ok(())
    }

    pub async fn rename_connection(
        &self,
        id: &str,
        name: String,
    ) -> Result<()> {
        if id == LOCAL {
            return Err(Error::CannotRenameLocal);
        }
        self.remotes.change(|configs| {
            let saved = configs.iter_mut().find(|c| c.id == id);
            let saved = saved.ok_or_else(|| Error::ConnectionNotFound(id.to_string()))?;
            saved.name.clone_from(&name);
            Ok(())
        })?;
        let _switching = self.switching.lock().await;
        {
            let mut guard = self.active.write().await;
            if guard.config().id == id {
                guard.set_name(name);
            }
        }
        self.emit_connection_changed().await;
        Ok(())
    }
}
