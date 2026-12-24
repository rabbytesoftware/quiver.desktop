use std::borrow::Cow;

use quiver_arrow_host::ProtocolResponse;
use wry::http::Response;
use wry::RequestAsyncResponder;

const NEVER_ANSWERED: u16 = 500;
const UNREADABLE_ANSWER: u16 = 502;

type Answer = Response<Cow<'static, [u8]>>;
type Reply = Box<dyn FnOnce(Answer) + Send>;

pub(super) struct PageReply(Option<Reply>);

impl PageReply {
    pub fn to(responder: RequestAsyncResponder) -> Self {
        Self::new(move |answer| responder.respond(answer))
    }

    #[cfg(test)]
    pub fn nowhere() -> Self {
        Self(None)
    }

    fn new(reply: impl FnOnce(Answer) + Send + 'static) -> Self {
        Self(Some(Box::new(reply)))
    }

    pub fn send(
        mut self,
        response: ProtocolResponse,
    ) {
        self.deliver(answer_of(response));
    }

    fn deliver(
        &mut self,
        answer: Answer,
    ) {
        if let Some(reply) = self.0.take() {
            reply(answer);
        }
    }
}

impl Drop for PageReply {
    fn drop(&mut self) {
        self.deliver(empty(NEVER_ANSWERED));
    }
}

fn answer_of(response: ProtocolResponse) -> Answer {
    let builder = response.headers.iter().fold(
        Response::builder().status(response.status),
        |builder, (name, value)| builder.header(name, value),
    );
    builder
        .body(Cow::Owned(response.body))
        .unwrap_or_else(|_| empty(UNREADABLE_ANSWER))
}

fn empty(status: u16) -> Answer {
    Response::builder()
        .status(status)
        .body(Cow::Borrowed(&[][..]))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{channel, Receiver};

    use quiver_arrow_host::Headers;

    use super::*;

    fn reply() -> (PageReply, Receiver<Answer>) {
        let (sent, answers) = channel();
        let reply = PageReply::new(move |answer| sent.send(answer).unwrap());
        (reply, answers)
    }

    fn response(headers: &[(&str, &str)]) -> ProtocolResponse {
        ProtocolResponse {
            id: 1,
            status: 200,
            headers: headers.iter().copied().collect::<Headers>(),
            body: b"hello".to_vec(),
        }
    }

    fn statuses(answers: &Receiver<Answer>) -> Vec<u16> {
        answers.try_iter().map(|a| a.status().as_u16()).collect()
    }

    #[test]
    fn an_answer_reaches_the_page_once() {
        let (reply, answers) = reply();
        reply.send(response(&[("content-type", "text/plain")]));
        let sent: Vec<Answer> = answers.try_iter().collect();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].status().as_u16(), 200);
        assert_eq!(sent[0].headers()["content-type"], "text/plain");
        assert_eq!(sent[0].body().as_ref(), b"hello");
    }

    #[test]
    fn a_request_nobody_answered_fails_instead_of_hanging() {
        let (reply, answers) = reply();
        drop(reply);
        assert_eq!(statuses(&answers), [NEVER_ANSWERED]);
    }

    #[test]
    fn an_answer_that_is_not_http_is_a_bad_gateway() {
        let (reply, answers) = reply();
        reply.send(response(&[("bad name", "x")]));
        assert_eq!(statuses(&answers), [UNREADABLE_ANSWER]);
    }
}
