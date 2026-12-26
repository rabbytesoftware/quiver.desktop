use serde_json::{json, Value};

use super::fake_change::Change;
use crate::core_api::{ApiError, ApiResult};

const NOT_FOUND: u16 = 404;
const REFUSED: u16 = 422;
const OK: u16 = 200;
const ENDED_AT: &str = "2026-12-23T14:10:00Z";

pub(super) type Answer = Result<ApiResult<Option<Value>>, ApiError>;

pub(super) struct FakeQueue {
    paused: bool,
    waiting: Vec<Value>,
    others: Vec<Value>,
}

fn refuse(
    status: u16,
    code: &str,
) -> ApiError {
    ApiError {
        code: Some(code.into()),
        ..ApiError::new(code.replace('_', " "), status)
    }
}

fn has_id(
    job: &Value,
    id: &str,
) -> bool {
    job["id"] == id
}

impl FakeQueue {
    pub(super) fn from_example(example: &Value) -> Self {
        let jobs = example["jobs"].as_array().cloned().unwrap_or_default();
        let (waiting, others) = jobs.into_iter().partition(|job| job["position"].is_u64());
        Self {
            paused: example["paused"] == true,
            waiting,
            others,
        }
    }

    pub(super) fn ids(&self) -> Vec<String> {
        self.waiting
            .iter()
            .chain(&self.others)
            .filter_map(|job| job["id"].as_str().map(str::to_string))
            .collect()
    }

    pub(super) fn body(&self) -> Value {
        let jobs: Vec<&Value> = self.waiting.iter().chain(&self.others).collect();
        json!({"paused": self.paused, "jobs": jobs})
    }

    pub(super) fn message(&self) -> String {
        let mut message = self.body();
        message["event"] = json!("queue");
        message.to_string()
    }

    fn renumber(&mut self) {
        for (position, job) in self.waiting.iter_mut().enumerate() {
            let stage = match position == 0 && !self.paused {
                true => "downloading",
                false => "queued",
            };
            job["position"] = json!(position);
            job["stage"] = json!(stage);
        }
    }

    fn place_of(
        &self,
        id: &str,
    ) -> Result<usize, ApiError> {
        if let Some(place) = self.waiting.iter().position(|job| has_id(job, id)) {
            return Ok(place);
        }
        let Some(job) = self.others.iter().find(|job| has_id(job, id)) else {
            return Err(refuse(NOT_FOUND, "download_not_found"));
        };
        match job["stage"].as_str() {
            Some("installing") => Err(refuse(REFUSED, "download_already_installing")),
            _ => Err(refuse(REFUSED, "download_finished")),
        }
    }

    fn check_front(place: usize) -> Result<(), ApiError> {
        match place {
            0 => Ok(()),
            _ => Err(refuse(REFUSED, "download_not_front")),
        }
    }

    fn pause(
        &mut self,
        place: usize,
    ) -> Result<(), ApiError> {
        Self::check_front(place)?;
        self.paused = true;
        Ok(())
    }

    fn resume(
        &mut self,
        place: usize,
    ) -> Result<(), ApiError> {
        Self::check_front(place)?;
        self.paused = false;
        Ok(())
    }

    fn move_job(
        &mut self,
        from: usize,
        to: usize,
    ) {
        let job = self.waiting.remove(from);
        self.waiting.insert(to.min(self.waiting.len()), job);
        self.paused = self.paused && to != 0;
    }

    fn cancel(
        &mut self,
        place: usize,
    ) {
        let mut job = self.waiting.remove(place);
        job["stage"] = json!("cancelled");
        job["position"] = Value::Null;
        job["finished_at"] = json!(ENDED_AT);
        self.others.push(job);
    }

    pub(super) fn change(
        &mut self,
        id: &str,
        change: Change,
    ) -> Answer {
        let place = self.place_of(id)?;
        match change {
            Change::Pause => self.pause(place)?,
            Change::Resume => self.resume(place)?,
            Change::Move(to) => self.move_job(place, to),
            Change::Cancel => self.cancel(place),
        }
        self.renumber();
        Ok(ApiResult {
            status: OK,
            data: None,
        })
    }

    pub(super) fn clear(&mut self) {
        self.others.retain(|job| job["stage"] == "installing");
    }
}
