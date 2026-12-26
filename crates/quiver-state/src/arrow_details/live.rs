use super::banner::EXECUTE;
use crate::domain::{ArrowDetail, ArrowEntry, OfferedMethod};

pub fn known_by_row(row: &ArrowEntry) -> ArrowDetail {
    let start = OfferedMethod {
        name: EXECUTE.into(),
        ..OfferedMethod::default()
    };
    ArrowDetail {
        namespace: row.namespace.clone(),
        name: row.name.clone(),
        state: row.state,
        awaits_state: row.awaits_state,
        user_installed: true,
        active_run: row.active_run.clone(),
        side_run: row.side_run.clone(),
        methods: Some(vec![start]),
        startable: row.startable,
        ..ArrowDetail::default()
    }
}

pub fn with_live(
    detail: ArrowDetail,
    entry: Option<&ArrowEntry>,
) -> ArrowDetail {
    let Some(entry) = entry else {
        return detail;
    };
    if entry.awaits_state {
        return ArrowDetail {
            startable: entry.startable,
            ..detail
        };
    }
    ArrowDetail {
        state: entry.state,
        active_run: entry.active_run.clone(),
        side_run: entry.side_run.clone(),
        last_return: entry.last_return.clone().or(detail.last_return),
        last_side_return: entry.last_side_return.clone().or(detail.last_side_return),
        startable: entry.startable,
        ..detail
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, ArrowState, LastReturn};

    fn run(method: &str) -> ActiveRun {
        ActiveRun {
            method: method.into(),
            ..ActiveRun::default()
        }
    }

    fn last(method: &str) -> LastReturn {
        LastReturn {
            method: method.into(),
            ..LastReturn::default()
        }
    }

    #[test]
    fn the_live_row_lies_over_what_was_read_once() {
        let read = ArrowDetail {
            name: "Game".into(),
            state: ArrowState::Ready,
            active_run: Some(run("_install")),
            last_return: Some(last("_install")),
            last_side_return: Some(last("map")),
            ..ArrowDetail::default()
        };
        let live = ArrowEntry {
            state: ArrowState::Running,
            active_run: Some(run("_execute")),
            side_run: Some(run("backup")),
            last_side_return: Some(last("announce")),
            startable: Some(false),
            ..ArrowEntry::default()
        };
        assert_eq!(
            with_live(read.clone(), Some(&live)),
            ArrowDetail {
                name: "Game".into(),
                state: ArrowState::Running,
                active_run: Some(run("_execute")),
                side_run: Some(run("backup")),
                last_return: Some(last("_install")),
                last_side_return: Some(last("announce")),
                startable: Some(false),
                ..ArrowDetail::default()
            }
        );
        let ended = with_live(read.clone(), Some(&ArrowEntry::default()));
        assert_eq!((ended.active_run, ended.side_run), (None, None));
        assert_eq!(with_live(read.clone(), None), read);
        let untold = ArrowEntry {
            awaits_state: true,
            ..ArrowEntry::default()
        };
        assert_eq!(with_live(read.clone(), Some(&untold)), read);
    }
}
