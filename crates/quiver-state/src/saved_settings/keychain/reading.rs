use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use futures_util::future::{BoxFuture, FutureExt, Shared};

use super::SecretName;
use crate::saved_settings::{hold, SavedSettings};

pub(in crate::saved_settings) type Reading =
    Shared<BoxFuture<'static, Result<Option<String>, String>>>;

pub(in crate::saved_settings) type Readings = Arc<Mutex<BTreeMap<SecretName, Reading>>>;

impl SavedSettings {
    fn ask(
        &self,
        account: &SecretName,
    ) -> Reading {
        let (saved, account) = (self.clone(), account.clone());
        let asked = tokio::task::spawn_blocking(move || {
            let answer = saved.secrets.get(&account);
            hold(&saved.readings).remove(&account);
            answer
        });
        let answer = async move { asked.await.unwrap_or_else(|err| Err(err.to_string())) };
        answer.boxed().shared()
    }

    pub(in crate::saved_settings) fn read_secret(
        &self,
        account: &SecretName,
    ) -> Reading {
        let mut readings = hold(&self.readings);
        let under_way = readings.get(account).cloned();
        if let Some(reading) = under_way.filter(|reading| reading.peek().is_none()) {
            return reading;
        }
        let reading = self.ask(account);
        readings.insert(account.clone(), reading.clone());
        reading
    }
}
