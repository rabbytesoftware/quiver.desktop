use ::http::{Response, StatusCode};

use super::health_answer::HealthAnswer;
use super::{Reply, Starter};
use crate::local::StarterId;

const STARTING: &str = "starting";
const FOLDER_IN_USE: &str = "another Core still uses this folder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::local::sidecar) struct Heard {
    pub reply: Reply,
    pub starter: Starter,
}

impl Heard {
    pub fn of_health(
        answer: &Response<Vec<u8>>,
        ours: &StarterId,
    ) -> Self {
        let said = serde_json::from_slice::<HealthAnswer>(answer.body()).unwrap_or_default();
        let reply = match (answer.status(), said.status.as_str()) {
            (status, _) if status.is_success() => Reply::Good,
            (StatusCode::SERVICE_UNAVAILABLE, STARTING) if said.reason == FOLDER_IN_USE => {
                Reply::WaitsForFolder
            }
            (StatusCode::SERVICE_UNAVAILABLE, STARTING) => Reply::Starting,
            _ => return Self::from(Reply::Bad),
        };
        let starter = match said.started_by {
            Some(id) if ours.is(&id) => Starter::Ours,
            Some(_) => Starter::SomebodyElse,
            None => Starter::Unnamed,
        };
        Self { reply, starter }
    }
}

impl From<Reply> for Heard {
    fn from(reply: Reply) -> Self {
        Self {
            reply,
            starter: Starter::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_tells_how_the_core_is_and_who_started_it() {
        let ours = StarterId::new();
        let own = format!(r#"{{"status":"ok","started_by":"{ours}"}}"#);
        let folder = format!(r#"{{"status":"starting","reason":"{FOLDER_IN_USE}"}}"#);
        for (status, body, reply, starter) in [
            (200, own.as_str(), Reply::Good, Starter::Ours),
            (200, r#"{"status":"ok"}"#, Reply::Good, Starter::Unnamed),
            (200, "", Reply::Good, Starter::Unnamed),
            (
                503,
                r#"{"status":"starting","reason":"its data","started_by":"a"}"#,
                Reply::Starting,
                Starter::SomebodyElse,
            ),
            (
                503,
                folder.as_str(),
                Reply::WaitsForFolder,
                Starter::Unnamed,
            ),
            (503, "busy", Reply::Bad, Starter::Unknown),
            (
                404,
                r#"{"status":"starting"}"#,
                Reply::Bad,
                Starter::Unknown,
            ),
        ] {
            let answer = Response::builder().status(status);
            let answer = answer.body(body.as_bytes().to_vec()).unwrap();
            let wanted = Heard { reply, starter };
            assert_eq!(Heard::of_health(&answer, &ours), wanted, "{status} {body}");
        }
    }
}
