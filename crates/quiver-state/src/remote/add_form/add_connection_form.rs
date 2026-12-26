use super::{AddStage, AddSubmission};
use crate::remote::address_problem::AddressProblem;
use crate::remote::pairing_code::PairingCode;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AddConnectionForm {
    pub stage: AddStage,
    pub name: String,
    pub url: String,
    pub code: PairingCode,
    pub problem: Option<AddressProblem>,
    found: Option<String>,
    checking: Option<String>,
    is_adding: bool,
}

impl AddConnectionForm {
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
        if self.url != url {
            self.code = PairingCode::default();
        }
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

    pub fn is_adding(&self) -> bool {
        self.is_adding
    }

    pub fn can_submit(&self) -> bool {
        self.code.is_complete() && !self.is_adding
    }

    pub fn submit(&mut self) -> Option<AddSubmission> {
        if !self.can_submit() {
            return None;
        }
        self.is_adding = true;
        Some(AddSubmission {
            name: self.name.trim().to_owned(),
            url: self.address(),
            code: self.code.digits().to_owned(),
        })
    }

    pub fn refused(&mut self) {
        self.is_adding = false;
    }
}
