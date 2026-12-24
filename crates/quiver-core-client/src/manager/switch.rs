use std::future::Future;
use std::mem;
use std::sync::Arc;

use tokio::task::JoinHandle;

use super::moved_address::MovedAddress;
use super::wish::Wish;
use super::{ConnectionManager, LOCAL};
use crate::bridge::WsBridgeManager;
use crate::local::LocalConnection;
use crate::remote::RemoteConnection;
use crate::types::{CoreStatus, QuiverConnection};
use crate::Result;

type Announcing = Option<JoinHandle<()>>;

impl ConnectionManager {
    pub(super) fn book_for(
        &self,
        id: &str,
    ) -> Arc<MovedAddress> {
        Arc::new(MovedAddress {
            id: id.to_owned(),
            switching: Arc::clone(&self.switching),
            https_only: Arc::clone(&self.https_only),
            listing: Arc::clone(&self.listing),
        })
    }

    pub async fn switch_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        self.switch_to(id, self.build_connection(id))
            .await
            .map(|_announce| ())
    }

    pub(super) async fn switch_to<F>(
        &self,
        id: &str,
        prepare: F,
    ) -> Result<Announcing>
    where
        F: Future<Output = Result<Box<dyn QuiverConnection>>>,
    {
        let wish = self.wishes.ask(id);
        let switched = self.fulfil(&wish, id, prepare).await;
        self.wishes.answered(&wish);
        switched
    }

    async fn fulfil<F>(
        &self,
        wish: &Wish,
        id: &str,
        prepare: F,
    ) -> Result<Announcing>
    where
        F: Future<Output = Result<Box<dyn QuiverConnection>>>,
    {
        let _switching = wish.while_it_holds(self.switching.lock()).await?;
        if self.active.read().await.config().id != id {
            return self.replace(wish, prepare).await;
        }
        if self.status.current() != CoreStatus::Disconnected {
            return Ok(None);
        }
        let turn = self.status.begin();
        let tried = match id {
            LOCAL => self.start_again(wish).await,
            _ => self.replace(wish, prepare).await,
        };
        if tried.is_err() {
            self.follow(&**self.active.read().await, turn, CoreStatus::Disconnected);
        }
        tried
    }

    async fn start_again(
        &self,
        wish: &Wish,
    ) -> Result<Announcing> {
        let active = self.active.read().await;
        let status = wish.while_it_holds(active.start()).await?;
        self.follow(&**active, self.status.begin(), status);
        Ok(self.announce_on_ready(&**active, status))
    }

    async fn replace<F>(
        &self,
        wish: &Wish,
        prepare: F,
    ) -> Result<Announcing>
    where
        F: Future<Output = Result<Box<dyn QuiverConnection>>>,
    {
        let connection = wish.while_it_holds(prepare).await??;
        let started = wish.while_it_holds(connection.start()).await;
        if started.is_err() {
            connection.teardown().await;
        }
        self.install(connection, started?).await
    }

    async fn build_connection(
        &self,
        id: &str,
    ) -> Result<Box<dyn QuiverConnection>> {
        if id == LOCAL {
            return Ok(Box::new(LocalConnection::new(self.deps.local.clone())));
        }
        let cfg = self.remotes.find(id)?;
        let token = self.deps.secrets.get(id)?;
        let conn = RemoteConnection::new(
            cfg.id,
            cfg.name,
            cfg.url.unwrap_or_default(),
            token,
            self.book_for(id),
        )
        .await?;
        Ok(Box::new(conn))
    }

    async fn install(
        &self,
        connection: Box<dyn QuiverConnection>,
        status: CoreStatus,
    ) -> Result<Announcing> {
        let before = self.status.current();
        let turn = self.status.begin();
        let installed = self.exchange(connection, status).await;
        if installed.is_err() {
            self.follow(&**self.active.read().await, turn, before);
            return installed;
        }
        self.listing.tell().await;
        self.follow(&**self.active.read().await, turn, status);
        installed
    }

    async fn exchange(
        &self,
        connection: Box<dyn QuiverConnection>,
        status: CoreStatus,
    ) -> Result<Announcing> {
        let mut active = self.active.write().await;
        let outgoing = self.put_in_place(&mut active, connection)?;
        retire_streams_and_teardown(&self.deps.bridge, outgoing.as_ref()).await;
        Ok(self.announce_on_ready(&**active, status))
    }

    fn put_in_place(
        &self,
        active: &mut Box<dyn QuiverConnection>,
        mut connection: Box<dyn QuiverConnection>,
    ) -> Result<Box<dyn QuiverConnection>> {
        let id = connection.config().id.clone();
        if id == LOCAL {
            return Ok(mem::replace(active, connection));
        }
        self.remotes.while_saved(&id, |saved| {
            connection.set_name(saved.name.clone());
            mem::replace(active, connection)
        })
    }
}

pub(super) async fn retire_streams_and_teardown(
    bridge: &WsBridgeManager,
    outgoing: &dyn QuiverConnection,
) {
    bridge.close_all();
    outgoing.teardown().await;
}
