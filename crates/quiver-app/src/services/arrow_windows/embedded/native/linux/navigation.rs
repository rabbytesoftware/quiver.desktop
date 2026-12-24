use std::time::Instant;

use gtk::glib::prelude::Cast as _;
use webkit2gtk::{
    NavigationPolicyDecision, NavigationPolicyDecisionExt as _, PolicyDecision,
    PolicyDecisionExt as _, PolicyDecisionType, URIRequestExt as _, WebView, WebViewExt as _,
};

use crate::services::arrow_windows::embedded::page::PageGate;

pub(super) fn steer(
    view: &WebView,
    gate: PageGate,
) {
    view.connect_decide_policy(move |_, decision, kind| {
        if kind != PolicyDecisionType::NavigationAction {
            return false;
        }
        decide(decision, &gate);
        true
    });
}

fn decide(
    decision: &PolicyDecision,
    gate: &PageGate,
) {
    let Some(link) = address_of(decision) else {
        return decision.ignore();
    };
    if gate.made_the_file(&link) {
        return decision.download();
    }
    if gate.stays(link, Instant::now()) {
        return decision.use_();
    }
    decision.ignore();
}

fn address_of(decision: &PolicyDecision) -> Option<String> {
    decision
        .downcast_ref::<NavigationPolicyDecision>()?
        .navigation_action()?
        .request()?
        .uri()
        .map(String::from)
}
