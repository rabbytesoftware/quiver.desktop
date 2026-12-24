use std::fmt;

use super::address_problem::AddressProblem;
use super::pairing_code::PairingCode;
use crate::hidden::Hidden;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AddStage {
    #[default]
    Details,
    Pairing,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AddSubmission {
    pub name: String,
    pub url: String,
    pub code: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AddConnectionForm {
    pub stage: AddStage,
    pub name: String,
    pub url: String,
    pub code: PairingCode,
    pub problem: Option<AddressProblem>,
    found: Option<String>,
    checking: Option<String>,
}

impl AddConnectionForm {
    /// Reopening starts clean.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn set_name(
        &mut self,
        name: &str,
    ) {
        self.name = name.to_owned();
    }

    pub fn set_url(
        &mut self,
        url: &str,
    ) {
        self.url = url.to_owned();
        self.found = None;
        self.checking = None;
        self.problem = None;
    }

    fn address(&self) -> String {
        self.found
            .clone()
            .unwrap_or_else(|| self.url.trim().to_owned())
    }

    pub fn is_checking(&self) -> bool {
        self.checking.is_some()
    }

    pub fn can_continue(&self) -> bool {
        !self.name.trim().is_empty() && !self.url.trim().is_empty() && !self.is_checking()
    }

    pub fn begin_check(&mut self) -> Option<String> {
        if !self.can_continue() {
            return None;
        }
        self.problem = None;
        self.checking = Some(self.address());
        self.checking.clone()
    }

    pub fn finish_check(
        &mut self,
        asked: &str,
        checked: Result<String, AddressProblem>,
    ) {
        if self.checking.as_deref() != Some(asked) {
            return;
        }
        self.checking = None;
        match checked {
            Ok(address) => {
                self.found = Some(address);
                self.stage = AddStage::Pairing;
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    pub fn back(&mut self) {
        self.stage = AddStage::Details;
    }

    pub fn can_submit(
        &self,
        busy: bool,
    ) -> bool {
        self.code.is_complete() && !busy
    }

    pub fn submit(
        &self,
        busy: bool,
    ) -> Option<AddSubmission> {
        self.can_submit(busy).then(|| AddSubmission {
            name: self.name.trim().to_owned(),
            url: self.address(),
            code: self.code.value(),
        })
    }
}

impl fmt::Debug for AddSubmission {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            name,
            url: _,
            code: _,
        } = self;
        f.debug_struct("AddSubmission")
            .field("name", name)
            .field("url", &Hidden)
            .field("code", &Hidden)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> AddConnectionForm {
        let mut form = AddConnectionForm::default();
        form.set_name("  Home ");
        form.set_url(" https://home:9 ");
        form
    }

    #[test]
    fn continue_needs_a_name_and_a_url() {
        let mut form = AddConnectionForm::default();
        assert!(!form.can_continue());
        form.set_name("Home");
        assert!(!form.can_continue());
        form.set_url("   ");
        assert!(!form.can_continue());
        form.set_url("https://home");
        assert!(form.can_continue());
        assert_eq!(AddConnectionForm::default().begin_check(), None);
    }

    #[test]
    fn a_reachable_url_moves_to_pairing_and_an_unreachable_one_stays_with_an_error() {
        let mut form = filled();
        assert_eq!(form.begin_check().as_deref(), Some("https://home:9"));
        assert!(
            form.is_checking() && !form.can_continue(),
            "no second check while one is in flight"
        );
        assert_eq!(form.begin_check(), None);
        form.finish_check("https://home:9", Err(AddressProblem::Unreachable));
        assert_eq!(
            (form.stage, form.problem.clone(), form.is_checking()),
            (AddStage::Details, Some(AddressProblem::Unreachable), false)
        );
        form.set_url("https://other");
        assert_eq!(form.problem, None, "editing the URL withdraws the error");
        form.begin_check();
        form.finish_check("https://other", Ok("https://other".into()));
        assert_eq!(form.stage, AddStage::Pairing);
    }

    #[test]
    fn an_answer_about_an_address_that_is_no_longer_typed_is_dropped() {
        let mut form = filled();
        form.set_url("http://old");
        form.begin_check();
        form.set_url("http://new");
        form.finish_check("http://old", Ok("https://old".into()));
        assert_eq!((form.stage, form.is_checking()), (AddStage::Details, false));

        assert_eq!(form.begin_check().as_deref(), Some("http://new"));
        form.finish_check("http://old", Err(AddressProblem::Unreachable));
        assert_eq!((&form.problem, form.is_checking()), (&None, true));
        form.finish_check("http://new", Ok("http://new".into()));
        form.code.paste("123456");
        let wanted = AddSubmission {
            name: "Home".into(),
            url: "http://new".into(),
            code: "123456".into(),
        };
        assert_eq!(form.submit(false), Some(wanted));
    }

    #[test]
    fn an_answer_that_comes_after_the_dialog_was_opened_anew_is_dropped() {
        let mut form = filled();
        form.begin_check();
        form.reset();
        form.finish_check("https://home:9", Ok("https://home:9".into()));
        assert_eq!(form, AddConnectionForm::default());
    }

    #[test]
    fn the_address_that_was_found_is_the_one_used_until_another_is_typed() {
        let mut form = filled();
        form.set_url("http://home");
        form.begin_check();
        form.finish_check("http://home", Ok("https://home".into()));
        form.code.paste("123456");
        let wanted = AddSubmission {
            name: "Home".into(),
            url: "https://home".into(),
            code: "123456".into(),
        };
        assert_eq!(form.submit(false), Some(wanted));
        form.back();
        assert_eq!(form.begin_check().as_deref(), Some("https://home"));
        form.finish_check("https://home", Err(AddressProblem::Unreachable));
        form.set_url("http://other");
        assert_eq!(form.begin_check().as_deref(), Some("http://other"));
    }

    #[test]
    fn submit_needs_a_complete_code_and_is_trimmed() {
        let mut form = filled();
        form.begin_check();
        form.finish_check("https://home:9", Ok("https://home:9".into()));
        assert_eq!(form.submit(false), None);
        form.code.paste("123456");
        assert_eq!(form.submit(true), None, "busy blocks a second submit");
        assert_eq!(
            form.submit(false),
            Some(AddSubmission {
                name: "Home".into(),
                url: "https://home:9".into(),
                code: "123456".into()
            })
        );
    }

    #[test]
    fn a_submission_tells_neither_its_address_nor_its_code() {
        let submission = AddSubmission {
            name: "Home".into(),
            url: "https://home:9".into(),
            code: "123456".into(),
        };
        assert_eq!(
            format!("{submission:?}"),
            r#"AddSubmission { name: "Home", url: [hidden], code: [hidden] }"#
        );
    }

    #[test]
    fn back_returns_to_details_and_reopening_starts_clean() {
        let mut form = filled();
        form.begin_check();
        form.finish_check("https://home:9", Ok("https://home".into()));
        assert_eq!(form.stage, AddStage::Pairing);
        form.back();
        assert_eq!(form.stage, AddStage::Details);
        form.reset();
        assert_eq!(form, AddConnectionForm::default());
    }
}
