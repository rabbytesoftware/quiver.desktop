use std::path::PathBuf;

pub struct Env {
    pub app_binary: PathBuf,
    pub tmp: PathBuf,
    pub test_name: String,
    pub results: Option<PathBuf>,
}

pub fn required(name: &str) -> String {
    optional(name).unwrap_or_else(|| {
        panic!("{name} is unset: this scenario runs only in the E2E box (make test-e2e-box)")
    })
}

pub fn optional(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

impl Env {
    pub fn load(scenario: &str) -> Self {
        let app_binary = PathBuf::from(required("QUIVER_E2E_APP_BINARY"));
        assert!(app_binary.is_file(), "no app at {}", app_binary.display());
        let tmp = optional("QUIVER_E2E_TMP")
            .map_or_else(|| std::env::temp_dir().join("quiver-e2e"), PathBuf::from);
        let test_name = optional("QUIVER_E2E_TEST_NAME").unwrap_or_else(|| scenario.to_string());
        Self {
            app_binary,
            tmp,
            test_name,
            results: optional("QUIVER_E2E_RESULTS").map(PathBuf::from),
        }
    }

    pub fn safe_name(&self) -> String {
        self.test_name.replace("::", "__")
    }

    pub fn evidence_dir(&self) -> Option<PathBuf> {
        let dir = self.results.as_ref()?.join(self.safe_name());
        std::fs::create_dir_all(&dir).expect("create the folder for pictures and logs");
        Some(dir)
    }
}
