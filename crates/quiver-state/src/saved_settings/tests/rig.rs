use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::domain::{ArrowVariable, ConsentPermission, DownloadJob, VariableType, INTERNET};
use crate::saved_settings::{
    MemorySecrets, MemorySettingsFile, SaveOutcome, SavedSettings, SecretName,
};

pub(crate) const HOST: &str = "local";
pub(crate) const GAME: &str = "game@stable";
pub(crate) const NIGHTLY: &str = "game@nightly";
pub(crate) const BETA: &str = "game@beta";
pub(crate) const OTHER: &str = "other@stable";
pub(crate) const UNRELATED: &str = "unrelated@stable";

pub(crate) struct Rig {
    pub(crate) file: MemorySettingsFile,
    pub(crate) secrets: MemorySecrets,
    pub(crate) saved: SavedSettings,
}

pub(crate) fn rig() -> Rig {
    let (file, secrets) = (MemorySettingsFile::default(), MemorySecrets::default());
    let saved = SavedSettings::new(Arc::new(file.clone()), Arc::new(secrets.clone()));
    Rig {
        file,
        secrets,
        saved,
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
    pub(crate) fn save(
        &self,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        self.saved.save(HOST, GAME, variable, value)
    }

    pub(crate) fn for_run(
        &self,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<BTreeMap<String, String>> {
        self.saved.values_for_run(HOST, arrow, variables)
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
        self.saved.save(HOST, arrow, &port(), "1").unwrap();
        self.saved.save(HOST, arrow, &token(), password).unwrap();
    }

    pub(crate) fn save_token(
        &self,
        arrow: &str,
        password: &str,
    ) -> SaveOutcome {
        self.saved.save(HOST, arrow, &token(), password).unwrap()
    }

    pub(crate) fn read(
        &self,
        arrows: &[&str],
        jobs: &[DownloadJob],
    ) {
        self.saved
            .keep_library(HOST, &library(arrows), jobs)
            .unwrap();
        self.saved.settle(HOST);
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
