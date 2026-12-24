use std::future::Future;
use std::mem;
use std::sync::Arc;

use tokio::task::JoinHandle;

use super::moved_address::MovedAddress;
use super::wishes::Wish;
use super::{ConnectionManager, LOCAL};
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
        let active = self.in_place().await;
        if active.config().id != id {
            return self.replace(wish, prepare).await;
        }
        if self.status.current() != CoreStatus::Disconnected {
            return Ok(None);
        }
        match id {
            LOCAL => self.start_again(wish, &*active).await,
            _ => self.connect_anew(wish, &*active, prepare).await,
        }
    }

    pub(super) async fn start_first(
        &self,
        wish: &Wish,
        active: &dyn QuiverConnection,
    ) -> Result<Announcing> {
        let _switching = wish.while_it_holds(self.switching.lock()).await?;
        self.start_again(wish, active).await
    }

    async fn start_again(
        &self,
        wish: &Wish,
        active: &dyn QuiverConnection,
    ) -> Result<Announcing> {
        let turn = self.status.begin();
        let started = wish.while_it_holds(active.start()).await;
        let status = started.as_ref().copied();
        self.follow(active, turn, status.unwrap_or(CoreStatus::Disconnected));
        Ok(self.announce_on_ready(active, started?))
    }

    async fn connect_anew<F>(
        &self,
        wish: &Wish,
        active: &dyn QuiverConnection,
        prepare: F,
    ) -> Result<Announcing>
    where
        F: Future<Output = Result<Box<dyn QuiverConnection>>>,
    {
        let turn = self.status.begin();
        let connected = self.replace(wish, prepare).await;
        if connected.is_err() {
            self.follow(active, turn, CoreStatus::Disconnected);
        }
        connected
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
        self.install(Arc::from(connection), started?).await
    }

    async fn build_connection(
        &self,
        id: &str,
    ) -> Result<Box<dyn QuiverConnection>> {
        if id == LOCAL {
            return Ok(Box::new(self.local.clone()));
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
        connection: Arc<dyn QuiverConnection>,
        status: CoreStatus,
    ) -> Result<Announcing> {
        let before = self.status.settled();
        let turn = self.status.begin();
        let outgoing = match self.put_in_place(&connection).await {
            Ok(outgoing) => outgoing,
            Err(refused) => {
                self.follow(&*self.in_place().await, turn, before);
                return Err(refused);
            }
        };
        self.listing.tell().await;
        self.follow(&*connection, turn, status);
        let announcing = self.announce_on_ready(&*connection, status);
        outgoing.teardown().await;
        Ok(announcing)
    }

    async fn put_in_place(
        &self,
        connection: &Arc<dyn QuiverConnection>,
    ) -> Result<Arc<dyn QuiverConnection>> {
        let mut active = self.active.write().await;
        let mut exchange = || {
            self.deps.bridge.close_all();
            mem::replace(&mut *active, Arc::clone(connection))
        };
        match connection.config().id.as_str() {
            LOCAL => Ok(exchange()),
            id => self.remotes.while_saved(id, |_saved| exchange()),
        }
    }
}
