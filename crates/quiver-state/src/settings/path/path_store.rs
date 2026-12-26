use super::PathStatus;
use crate::arrow_details::invoke::ActionFailure;
use crate::transport::http_status::NOT_FOUND;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PathStore {
    pub status: Option<PathStatus>,
    pub loading: bool,
    pub setting_up: bool,
    pub unavailable: bool,
    pub error: Option<String>,
    pub setup_error: Option<String>,
}

impl Default for PathStore {
    fn default() -> Self {
        Self {
            status: None,
            loading: true,
            setting_up: false,
            unavailable: false,
            error: None,
            setup_error: None,
        }
    }
}

impl PathStore {
    pub fn begin_load(&mut self) {
        self.loading = true;
        self.error = None;
        self.setup_error = None;
        self.unavailable = false;
    }

    pub fn loaded(
        &mut self,
        result: Result<PathStatus, ActionFailure>,
    ) {
        self.loading = false;
        match result {
            Ok(status) => self.status = Some(status),
            Err(failure) if failure.status == Some(NOT_FOUND) => self.unavailable = true,
            Err(failure) => self.error = Some(failure.message),
        }
    }

    pub fn begin_setup(&mut self) {
        self.setting_up = true;
        self.setup_error = None;
    }

    pub fn setup_done(
        &mut self,
        result: Result<PathStatus, ActionFailure>,
    ) {
        self.setting_up = false;
        match result {
            Ok(status) => self.status = Some(status),
            Err(failure) => self.setup_error = Some(failure.message),
        }
    }
}
