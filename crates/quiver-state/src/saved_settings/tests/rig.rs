use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::Arc;

use tokio::runtime::{Builder, Runtime};

use crate::domain::{ArrowVariable, ConsentPermission, DownloadJob, VariableType, INTERNET};
use crate::saved_settings::{
    MemorySecrets, MemorySettingsFile, SaveOutcome, SavedArrow, SavedSettings, SecretName,
    UnsavedValues,
};

pub(crate) const HOST: &str = "local";
pub(crate) const GAME: &str = "game@stable";
pub(crate) const NIGHTLY: &str = "game@nightly";
pub(crate) const BETA: &str = "game@beta";
pub(crate) const OTHER: &str = "other@stable";

pub(crate) struct Rig {
    pub(crate) file: MemorySettingsFile,
    pub(crate) secrets: MemorySecrets,
    pub(crate) saved: SavedSettings,
    runtime: Runtime,
}

pub(crate) fn rig() -> Rig {
    rig_over(MemorySettingsFile::default(), MemorySecrets::default())
}

fn rig_over(
    file: MemorySettingsFile,
    secrets: MemorySecrets,
) -> Rig {
    let saved = SavedSettings::new(Arc::new(file.clone()), Arc::new(secrets.clone()));
    Rig {
        file,
        secrets,
        saved,
        runtime: Builder::new_current_thread().enable_all().build().unwrap(),
    }
}

pub(crate) fn variable(
    name: &str,
    var_type: VariableType,
    sensitive: Option<bool>,
) -> ArrowVariable {
    ArrowVariable {
        name: name.into(),
        description: String::new(),
        var_type,
        default: None,
        values: None,
        min: None,
        max: Some(65535.0),
        sensitive,
    }
}

pub(crate) fn port() -> ArrowVariable {
    variable("PORT", VariableType::Number, None)
}

pub(crate) fn token() -> ArrowVariable {
    variable("TOKEN", VariableType::String, Some(true))
}

pub(crate) fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).into(), (*value).into()))
        .collect()
}

pub(crate) fn secret(
    arrow: &str,
    variable: &str,
) -> SecretName {
    SecretName::new(HOST, arrow, variable)
}

pub(crate) fn port_permission() -> Vec<ConsentPermission> {
    vec![ConsentPermission {
        kind: INTERNET.into(),
        arrow: GAME.into(),
        ports: vec!["GAME_PORT".into()],
    }]
}

impl Rig {
    pub(crate) fn restarted(&self) -> Rig {
        rig_over(self.file.clone(), self.secrets.clone())
    }

    pub(crate) fn save(
        &self,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        self.save_on(HOST, GAME, variable, value)
    }

    pub(crate) fn save_on(
        &self,
        host: &str,
        arrow: &str,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        self.wait(self.saved.start_saving(host, arrow).save(variable, value))
    }

    pub(crate) fn wait<T>(
        &self,
        work: impl Future<Output = T>,
    ) -> T {
        self.runtime.block_on(work)
    }

    pub(crate) fn account(
        &self,
        host: &str,
        arrow: &str,
    ) -> SecretName {
        let label = &self.saved.of(host, arrow).accounts["TOKEN"];
        SecretName::new(host, label, "TOKEN")
    }

    pub(crate) fn clean(&self) {
        self.wait(async { self.saved.clean_up_every_host().await })
            .unwrap();
    }

    pub(crate) fn mark(
        &self,
        arrow: &str,
        variables: &[&str],
    ) {
        let names = variables.iter().map(|variable| secret(arrow, variable));
        self.saved
            .change_host(HOST, |saved| {
                names.for_each(|name| saved.mark_not_saved(&name));
            })
            .unwrap();
    }

    pub(crate) fn fill_and_allow(
        &self,
        arrow: &str,
        password: &str,
    ) -> SavedArrow {
        self.fill(arrow, password);
        self.saved
            .allow(HOST, arrow, "_execute", &port_permission())
            .unwrap();
        self.saved.of(HOST, arrow)
    }

    pub(crate) fn protect(&self) {
        let name = secret(GAME, "TOKEN");
        let moving = async { self.saved.protect(&name).unwrap().unwrap().await };
        self.wait(moving).unwrap().unwrap();
    }

    pub(crate) fn until_nothing_is_written(&self) {
        let mut changes = self.saved.store().subscribe();
        while !self.saved.store().read(UnsavedValues::is_empty) {
            self.wait(changes.changed()).unwrap();
        }
    }

    pub(crate) fn kept_secrets(&self) -> BTreeMap<SecretName, String> {
        self.clean();
        let mut left = self.secrets.all();
        let mut owned = BTreeMap::new();
        for host in self.saved.hosts() {
            for (arrow, saved) in self.saved.read_host(&host).unwrap().arrows {
                for (variable, label) in saved.accounts {
                    let secret = left.remove(&SecretName::new(&host, &label, &variable));
                    let name = SecretName::new(&host, &arrow, &variable);
                    owned.extend(secret.map(|secret| (name, secret)));
                }
            }
        }
        for (account, secret) in left {
            let nobody = format!("nobody: {}", account.arrow);
            owned.insert(
                SecretName::new(&account.host, &nobody, &account.variable),
                secret,
            );
        }
        owned
    }

    pub(crate) fn for_run(
        &self,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<BTreeMap<String, String>> {
        self.wait(self.saved.values_for_run(HOST, arrow, variables))
    }
}

pub(crate) fn library(arrows: &[&str]) -> BTreeSet<String> {
    arrows.iter().map(ToString::to_string).collect()
}

impl Rig {
    pub(crate) fn fill(
        &self,
        arrow: &str,
        password: &str,
    ) {
        self.save_on(HOST, arrow, &port(), "1").unwrap();
        self.save_token(arrow, password);
    }

    pub(crate) fn save_token(
        &self,
        arrow: &str,
        password: &str,
    ) -> SaveOutcome {
        self.save_on(HOST, arrow, &token(), password).unwrap()
    }

    pub(crate) fn read(
        &self,
        arrows: &[&str],
        jobs: &[DownloadJob],
    ) {
        self.saved
            .keep_library(HOST, &library(arrows), jobs)
            .unwrap();
    }

    pub(crate) fn held(
        &self,
        arrow: &str,
    ) -> BTreeMap<String, String> {
        self.for_run(arrow, &[port(), token()]).unwrap()
    }

    pub(crate) fn known(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().library
    }

    pub(crate) fn held_versions(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().held
    }
}

pub(crate) fn filled(password: &str) -> BTreeMap<String, String> {
    values(&[("PORT", "1"), ("TOKEN", password)])
}

pub(crate) fn token_of(
    arrow: &str,
    password: &str,
) -> (SecretName, String) {
    (secret(arrow, "TOKEN"), password.to_string())
}

pub(crate) fn old_key() -> ArrowVariable {
    variable("OLD_KEY", VariableType::String, Some(true))
}
