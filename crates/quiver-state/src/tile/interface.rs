use crate::domain::{ArrowEntry, ArrowState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interface {
    #[default]
    None,
    Window,
}

impl From<&ArrowEntry> for Interface {
    fn from(entry: &ArrowEntry) -> Self {
        let surface = entry
            .active_run
            .as_ref()
            .and_then(|run| run.surface.as_ref())
            .filter(|_| entry.state == ArrowState::Running);
        match surface {
            Some(surface) if surface.ready => Self::Window,
            _ => Self::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, ArrowSurface, SurfaceMode};
    use crate::library::fixtures::plain;

    #[test]
    fn an_arrow_has_an_interface_while_it_runs_and_its_page_answers() {
        let surface = |ready| {
            Some(ArrowSurface {
                mode: SurfaceMode::Listen,
                path: "/".into(),
                ready,
            })
        };
        for (state, surface, expected) in [
            (ArrowState::Running, surface(true), Interface::Window),
            (ArrowState::Running, surface(false), Interface::None),
            (ArrowState::Running, None, Interface::None),
            (ArrowState::Stopping, surface(true), Interface::None),
        ] {
            let run = ActiveRun {
                surface,
                ..ActiveRun::default()
            };
            let entry = ArrowEntry {
                state,
                active_run: Some(run),
                ..plain("app")
            };
            assert_eq!(Interface::from(&entry), expected, "{state:?}");
        }
    }
}
