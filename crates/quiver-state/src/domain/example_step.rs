use super::{StepProgress, StepStatus};

pub(crate) fn example_step(
    index: u32,
    title: &str,
    status: StepStatus,
) -> StepProgress {
    StepProgress {
        index,
        title: title.into(),
        status,
        step_type: "run".into(),
        error: None,
        note: None,
        output: None,
        download: None,
    }
}

pub(crate) fn example_steps(statuses: &[StepStatus]) -> Vec<StepProgress> {
    (0..)
        .zip(statuses)
        .map(|(index, status)| example_step(index, &format!("Step {}", index + 1), *status))
        .collect()
}
