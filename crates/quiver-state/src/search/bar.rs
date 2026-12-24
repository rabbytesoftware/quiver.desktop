//! The sidebar search field's rules (port of `search-bar.tsx`). The URL stays the source of truth; the
//! debounce sits in front of it (spec 2.5).

use super::resolve::{looks_like_namespace, NamespaceTarget};

pub const LOCAL_DEBOUNCE_MS: u64 = 150;

/// Where committing the draft goes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CommitTarget {
    /// An empty query has nothing to show: go Home instead of a blank results page.
    Home {
        replace: bool,
    },
    Results {
        query: String,
        replace: bool,
    },
}

pub fn commit_target(
    next: &str,
    showing_results: bool,
) -> CommitTarget {
    if next.is_empty() {
        CommitTarget::Home {
            replace: showing_results,
        }
    } else {
        CommitTarget::Results {
            query: next.to_owned(),
            replace: showing_results,
        }
    }
}

/// What Enter does once the lookup (if any) has answered.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SubmitAction {
    GoTo(NamespaceTarget),
    /// Fire the pass now, not after the debounce (spec 2.2). `request_submit` carries the exact draft
    /// through the store: the mounted controller is a sibling of the field. Only for a non-blank draft.
    Search {
        request_submit: Option<String>,
        then: CommitTarget,
    },
}

/// Enter is also "take me there": if what is typed names a real arrow or collection, that beats a search
/// for it. Only on Enter -- resolving on every keystroke would fire two lookups per character.
pub fn needs_namespace_lookup(draft: &str) -> bool {
    looks_like_namespace(draft)
}

pub fn submit_action(
    draft: &str,
    resolved: Option<NamespaceTarget>,
    showing_results: bool,
) -> SubmitAction {
    if let Some(target) = resolved.filter(|_| !draft.trim().is_empty()) {
        return SubmitAction::GoTo(target);
    }
    SubmitAction::Search {
        request_submit: (!draft.trim().is_empty()).then(|| draft.to_owned()),
        then: commit_target(draft, showing_results),
    }
}

#[cfg(test)]
mod tests {
    use super::super::resolve::TargetKind;
    use super::*;

    #[test]
    fn an_empty_query_goes_home_replacing_the_results_entry() {
        assert_eq!(
            commit_target("", true),
            CommitTarget::Home { replace: true }
        );
        assert_eq!(
            commit_target("", false),
            CommitTarget::Home { replace: false }
        );
        assert_eq!(
            commit_target("rust", true),
            CommitTarget::Results {
                query: "rust".into(),
                replace: true
            }
        );
    }

    #[test]
    fn enter_on_a_resolved_namespace_navigates_there() {
        let target = NamespaceTarget {
            kind: TargetKind::Arrow,
            namespace: "github.com/a/b".into(),
        };
        assert_eq!(
            submit_action("github.com/a/b", Some(target.clone()), false),
            SubmitAction::GoTo(target)
        );
    }

    #[test]
    fn enter_otherwise_fires_the_pass_now_and_commits() {
        assert_eq!(
            submit_action("rust", None, true),
            SubmitAction::Search {
                request_submit: Some("rust".into()),
                then: CommitTarget::Results {
                    query: "rust".into(),
                    replace: true
                },
            }
        );
        assert_eq!(
            submit_action("   ", None, false),
            SubmitAction::Search {
                request_submit: None,
                then: CommitTarget::Results {
                    query: "   ".into(),
                    replace: false
                },
            }
        );
    }

    #[test]
    fn only_namespace_shaped_drafts_are_looked_up() {
        assert!(needs_namespace_lookup("github.com/a/b"));
        assert!(!needs_namespace_lookup("rust"));
    }
}
