pub(super) const MAX_FRAME_BYTES: usize = 1024 * 1024;

#[derive(Default)]
pub struct NdjsonSplitter {
    pub(super) tail: Vec<u8>,
    discarding: bool,
}

fn oversize_marker() -> String {
    serde_json::json!({
        "type": "out",
        "stream": "stderr",
        "data": "[quiver: a line of output was too long to display and was dropped]\n",
    })
    .to_string()
}

impl NdjsonSplitter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(
        &mut self,
        chunk: &[u8],
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let mut rest = chunk;
        while let Some(end) = rest.iter().position(|byte| *byte == b'\n') {
            self.keep(&rest[..end]);
            lines.extend(self.finish());
            rest = &rest[end + 1..];
        }
        self.keep(rest);
        lines
    }

    fn keep(
        &mut self,
        part: &[u8],
    ) {
        if self.discarding {
            return;
        }
        self.tail.extend_from_slice(part);
        if self.tail.len() > MAX_FRAME_BYTES {
            self.tail.clear();
            self.discarding = true;
        }
    }

    pub fn finish(&mut self) -> Option<String> {
        if self.discarding {
            self.discarding = false;
            self.tail.clear();
            return Some(oversize_marker());
        }
        Self::take(&mut self.tail)
    }

    fn take(buf: &mut Vec<u8>) -> Option<String> {
        let line = String::from_utf8_lossy(buf)
            .trim_end_matches('\r')
            .to_owned();
        buf.clear();
        (!line.trim().is_empty()).then_some(line)
    }
}
