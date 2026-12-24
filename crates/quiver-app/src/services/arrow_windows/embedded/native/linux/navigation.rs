use std::time::Instant;

use gtk::glib::prelude::Cast as _;
use webkit2gtk::{
    NavigationPolicyDecision, NavigationPolicyDecisionExt as _, PolicyDecision,
    PolicyDecisionExt as _, PolicyDecisionType, ResponsePolicyDecision,
    ResponsePolicyDecisionExt as _, URIRequestExt as _, WebView, WebViewExt as _,
};

use crate::services::arrow_windows::embedded::page::{Choice, PageGate};

pub(super) fn steer(
    view: &WebView,
    gate: PageGate,
) {
    view.connect_decide_policy(move |_, decision, kind| match kind {
        PolicyDecisionType::NavigationAction => {
            leave(decision, &gate);
            true
        }
        PolicyDecisionType::Response if answers_with_a_file(decision, &gate) => {
            decision.ignore();
            true
        }
        _ => false,
    });
}

fn leave(
    decision: &PolicyDecision,
    gate: &PageGate,
) {
    let Some(link) = link_of(decision) else {
        return decision.ignore();
    };
    let choice = gate.choice(&link);
    gate.acts_on(choice, link, Instant::now());
    match choice {
        Choice::Stay | Choice::Download => decision.use_(),
        Choice::Browser | Choice::Ignore => decision.ignore(),
    }
}

fn answers_with_a_file(
    decision: &PolicyDecision,
    gate: &PageGate,
) -> bool {
    answered_link_of(decision).is_some_and(|link| gate.is_a_file_of_the_page(&link))
}

fn link_of(decision: &PolicyDecision) -> Option<String> {
    decision
        .downcast_ref::<NavigationPolicyDecision>()?
        .navigation_action()?
        .request()?
        .uri()
        .map(String::from)
}

fn answered_link_of(decision: &PolicyDecision) -> Option<String> {
    decision
        .downcast_ref::<ResponsePolicyDecision>()?
        .request()?
        .uri()
        .map(String::from)
}
