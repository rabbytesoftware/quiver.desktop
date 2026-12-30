use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body_util::Full;
use hyper::body::{Body, Frame, SizeHint};

use super::connection_mark::ConnectionMark;

pub(super) struct MarkingBody {
    content: Full<Bytes>,
    mark: ConnectionMark,
}

impl MarkingBody {
    pub fn new(
        content: Vec<u8>,
        mark: ConnectionMark,
    ) -> Self {
        Self {
            content: Full::from(content),
            mark,
        }
    }
}

impl Body for MarkingBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        Pin::new(&mut self.content).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.mark.connected();
        self.content.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.content.size_hint()
    }
}
