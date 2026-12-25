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
        while !rest.is_empty() {
            match rest.iter().position(|b| *b == b'\n') {
                Some(i) => {
                    let (head, tail) = rest.split_at(i);
                    rest = &tail[1..];
                    if self.discarding {
                        self.discarding = false;
                        self.tail.clear();
                        lines.push(oversize_marker());
                        continue;
                    }
                    self.tail.extend_from_slice(head);
                    if self.tail.len() > MAX_FRAME_BYTES {
                        self.tail.clear();
                        lines.push(oversize_marker());
                        continue;
                    }
                    if let Some(line) = Self::take(&mut self.tail) {
                        lines.push(line);
                    }
                }
                None => {
                    if !self.discarding {
                        self.tail.extend_from_slice(rest);
                        if self.tail.len() > MAX_FRAME_BYTES {
                            self.tail.clear();
                            self.discarding = true;
                        }
                    }
                    break;
                }
            }
        }
        lines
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
