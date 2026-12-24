use super::address_problem::AddressProblem;
use super::pairing_code::PairingCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AddStage {
    #[default]
    Details,
    Pairing,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AddSubmission {
    pub name: String,
    pub url: String,
    pub code: String,
}

/// A daemon worth pairing with is one worth reaching first: stage one collects Name and URL and
/// health-checks the URL before stage two ever asks for a pairing code that only the right machine could
/// accept anyway.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AddConnectionForm {
    pub stage: AddStage,
    pub name: String,
    pub url: String,
    pub code: PairingCode,
    pub problem: Option<AddressProblem>,
    pub checking: bool,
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
        self.problem = None;
    }

    pub fn can_continue(&self) -> bool {
        !self.name.trim().is_empty() && !self.url.trim().is_empty() && !self.checking
    }

    pub fn begin_check(&mut self) -> Option<String> {
        if !self.can_continue() {
            return None;
        }
        self.problem = None;
        self.checking = true;
        Some(self.url.trim().to_owned())
    }

    pub fn finish_check(
        &mut self,
        checked: Result<(), AddressProblem>,
    ) {
        self.checking = false;
        self.problem = checked.err();
        if self.problem.is_none() {
            self.stage = AddStage::Pairing;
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
            url: self.url.trim().to_owned(),
            code: self.code.value(),
        })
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
            form.checking && !form.can_continue(),
            "no second check while one is in flight"
        );
        assert_eq!(form.begin_check(), None);
        form.finish_check(Err(AddressProblem::Unreachable));
        assert_eq!(
            (form.stage, form.problem.clone(), form.checking),
            (AddStage::Details, Some(AddressProblem::Unreachable), false)
        );
        form.set_url("https://other");
        assert_eq!(form.problem, None, "editing the URL withdraws the error");
        form.begin_check();
        form.finish_check(Ok(()));
        assert_eq!(form.stage, AddStage::Pairing);
    }

    #[test]
    fn submit_needs_a_complete_code_and_is_trimmed() {
        let mut form = filled();
        form.finish_check(Ok(()));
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
    fn back_returns_to_details_and_reopening_starts_clean() {
        let mut form = filled();
        form.finish_check(Ok(()));
        form.back();
        assert_eq!(form.stage, AddStage::Details);
        form.reset();
        assert_eq!(form, AddConnectionForm::default());
    }
}
