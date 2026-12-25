#[cfg(unix)]
mod sys;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub soft: u64,
    pub hard: u64,
}

pub fn target_soft_limit(
    soft: u64,
    hard: u64,
    max_per_proc: u64,
) -> Option<u64> {
    let target = hard.min(max_per_proc);
    (target > soft).then_some(target)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Raised { from: u64, to: u64 },
    AlreadyGenerous(u64),
    Failed(String),
}

impl std::fmt::Display for Outcome {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Raised { from, to } => {
                write!(f, "raised the open-file soft limit from {from} to {to}")
            }
            Self::AlreadyGenerous(soft) => {
                write!(f, "open-file soft limit is already {soft}")
            }
            Self::Failed(why) => {
                write!(f, "could not raise the open-file limit: {why}")
            }
        }
    }
}

pub fn raise_with<G, S>(
    get: G,
    set: S,
    max_per_proc: u64,
) -> Outcome
where
    G: FnOnce() -> Result<Limits, String>,
    S: FnOnce(u64) -> Result<(), String>,
{
    let limits = match get() {
        Ok(l) => l,
        Err(why) => return Outcome::Failed(format!("reading it failed: {why}")),
    };

    let Some(target) = target_soft_limit(limits.soft, limits.hard, max_per_proc) else {
        return Outcome::AlreadyGenerous(limits.soft);
    };

    match set(target) {
        Ok(()) => Outcome::Raised {
            from: limits.soft,
            to: target,
        },
        Err(why) => Outcome::Failed(format!("{} -> {target} refused: {why}", limits.soft)),
    }
}

#[cfg(unix)]
pub fn raise() -> Outcome {
    raise_with(sys::get_rlimit, sys::set_rlimit, sys::max_files_per_proc())
}

#[cfg(not(unix))]
pub fn raise() -> Outcome {
    Outcome::AlreadyGenerous(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_the_per_process_ceiling_when_the_hard_limit_is_unlimited() {
        assert_eq!(
            target_soft_limit(256, u64::MAX, 61_440),
            Some(61_440),
            "a GUI app inherits 256 and must climb to the kernel's real ceiling"
        );
    }

    #[test]
    fn never_asks_for_more_than_the_hard_limit() {
        assert_eq!(
            target_soft_limit(256, 1024, 61_440),
            Some(1024),
            "a hard limit below the kernel's ceiling is the binding one"
        );
    }

    #[test]
    fn leaves_an_already_generous_limit_alone() {
        assert_eq!(target_soft_limit(61_440, u64::MAX, 61_440), None);
        assert_eq!(
            target_soft_limit(70_000, u64::MAX, 61_440),
            None,
            "a soft limit above the ceiling is someone else's deliberate choice"
        );
    }

    #[test]
    fn every_outcome_renders_its_numbers() {
        assert_eq!(
            Outcome::Raised {
                from: 256,
                to: 61_440
            }
            .to_string(),
            "raised the open-file soft limit from 256 to 61440"
        );
        assert_eq!(
            Outcome::AlreadyGenerous(61_440).to_string(),
            "open-file soft limit is already 61440"
        );
        assert_eq!(
            Outcome::Failed("nope".into()).to_string(),
            "could not raise the open-file limit: nope"
        );
    }

    #[test]
    fn raises_the_soft_limit_to_the_binding_ceiling() {
        let outcome = raise_with(
            || {
                Ok(Limits {
                    soft: 256,
                    hard: u64::MAX,
                })
            },
            |target| {
                assert_eq!(target, 61_440, "must claim the ceiling, not the hard limit");
                Ok(())
            },
            61_440,
        );
        assert_eq!(
            outcome,
            Outcome::Raised {
                from: 256,
                to: 61_440
            }
        );
    }

    #[test]
    fn reports_an_already_generous_limit_without_setting_anything() {
        let outcome = raise_with(
            || {
                Ok(Limits {
                    soft: 61_440,
                    hard: u64::MAX,
                })
            },
            |_| panic!("must not call setrlimit when nothing needs raising"),
            61_440,
        );
        assert_eq!(outcome, Outcome::AlreadyGenerous(61_440));
    }

    #[test]
    fn surfaces_a_failure_to_read_the_current_limit() {
        let outcome = raise_with(
            || Err("EPERM".into()),
            |_| panic!("must not set a limit it failed to read"),
            61_440,
        );
        assert_eq!(outcome, Outcome::Failed("reading it failed: EPERM".into()));
    }

    #[test]
    fn surfaces_a_refused_raise_with_both_numbers() {
        let outcome = raise_with(
            || {
                Ok(Limits {
                    soft: 256,
                    hard: 1024,
                })
            },
            |_| Err("EINVAL".into()),
            61_440,
        );
        assert_eq!(
            outcome,
            Outcome::Failed("256 -> 1024 refused: EINVAL".into()),
            "the message has to name the limit it tried to claim"
        );
    }

    #[cfg(unix)]
    #[test]
    fn raise_lifts_this_process_clear_of_the_default_ceiling() {
        let outcome = raise();
        eprintln!("fdlimit: {outcome}");
        assert!(
            !matches!(outcome, Outcome::Failed(_)),
            "the raise must not fail: {outcome}"
        );

        let limits = sys::get_rlimit().expect("reading the limit back must work");
        assert!(
            limits.soft > 256,
            "soft limit is still {}; the app would hit EMFILE under ordinary \
			 use and would report quiver.core as unreachable because of it",
            limits.soft
        );
    }
}
