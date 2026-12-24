use super::entries::{NewEntry, Note, Stream, Tone};
use super::frames::{parse_exec_frame, ExecFrame};

const LONGEST_LINE: usize = 1 << 20;
const ESCAPE_STARTS: char = '\u{1b}';

fn without_sequences(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, sequence)) = rest.split_once(ESCAPE_STARTS) {
        shown.push_str(before);
        let ended = after_sequence(sequence);
        if ended.is_none() {
            shown.push(ESCAPE_STARTS);
        }
        rest = ended.unwrap_or(sequence);
    }
    shown.push_str(rest);
    shown
}

fn clean(text: &str) -> String {
    last_state(&without_sequences(text)).to_owned()
}

fn shows_something(text: &str) -> bool {
    let shown = without_sequences(text);
    let before_a_cut_sequence = shown.split(ESCAPE_STARTS).next();
    before_a_cut_sequence.is_some_and(|text| !text.is_empty())
}

fn after_sequence(sequence: &str) -> Option<&str> {
    let is_command = |letter: char| letter.is_ascii_alphabetic();
    if let Some(letters) = sequence.strip_prefix(['(', ')']) {
        return letters.strip_prefix(|letter: char| letter.is_ascii_alphanumeric());
    }
    let is_parameter = |letter: char| letter.is_ascii_digit() || matches!(letter, ';' | '?');
    let command = sequence.strip_prefix('[')?.trim_start_matches(is_parameter);
    command.strip_prefix(is_command)
}

fn last_state(line: &str) -> &str {
    let line = line.trim_end_matches('\r');
    line.rsplit_once('\r').map_or(line, |(_, last)| last)
}

fn forget_what_was_rewritten(line: &mut String) {
    let written = line.trim_end_matches('\r');
    let Some((_, last)) = written.rsplit_once('\r') else {
        return;
    };
    if shows_something(last) {
        line.drain(..written.len() - last.len());
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct ExecStep {
    pub entries: Vec<NewEntry>,
    pub ended: bool,
}

#[derive(Debug, Default)]
pub struct ExecOutput {
    stdout: String,
    stderr: String,
    finished: bool,
}

impl ExecOutput {
    fn lines(
        &mut self,
        stream: Stream,
        data: &str,
    ) -> Vec<NewEntry> {
        let pending = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        let mut lines = Vec::new();
        for piece in data.split_inclusive('\n') {
            let line = piece.strip_suffix('\n');
            pending.push_str(line.unwrap_or(piece));
            forget_what_was_rewritten(pending);
            if line.is_some() || pending.len() > LONGEST_LINE {
                let text = clean(&std::mem::take(pending));
                lines.push(NewEntry::Out { stream, text });
            }
        }
        lines
    }

    pub fn flush(&mut self) -> Vec<NewEntry> {
        let mut out = Vec::new();
        for (stream, pending) in [
            (Stream::Stdout, &mut self.stdout),
            (Stream::Stderr, &mut self.stderr),
        ] {
            if !pending.is_empty() {
                out.push(NewEntry::Out {
                    stream,
                    text: clean(pending),
                });
                pending.clear();
            }
        }
        out
    }

    pub fn on_frame(
        &mut self,
        text: &str,
    ) -> ExecStep {
        if self.finished {
            return ExecStep::default();
        }
        let note = |note| NewEntry::Note {
            tone: Tone::Error,
            note,
        };
        match parse_exec_frame(text) {
            ExecFrame::Out { stream, data } => ExecStep {
                entries: self.lines(stream, &data),
                ended: false,
            },
            ExecFrame::Exit { code, error } => {
                let mut entries = self.flush();
                if code != 0 {
                    entries.push(note(Note::Exit { code, error }));
                }
                self.finished = true;
                ExecStep {
                    entries,
                    ended: true,
                }
            }
            ExecFrame::Error { status, message } => {
                let mut entries = self.flush();
                entries.push(note(if status > 0 {
                    Note::Refused { status, message }
                } else {
                    Note::Text(message)
                }));
                self.finished = true;
                ExecStep {
                    entries,
                    ended: true,
                }
            }
            ExecFrame::Raw(text) => ExecStep {
                entries: vec![NewEntry::Out {
                    stream: Stream::Stdout,
                    text,
                }],
                ended: false,
            },
        }
    }

    pub fn abandon(&mut self) {
        self.finished = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(
        stream: Stream,
        text: &str,
    ) -> NewEntry {
        NewEntry::Out {
            stream,
            text: text.into(),
        }
    }

    fn frame(
        stream: &str,
        data: &str,
    ) -> String {
        serde_json::json!({"type":"out","stream":stream,"data":data}).to_string()
    }

    #[test]
    fn output_is_shown_a_line_at_a_time_joining_a_line_split_across_frames() {
        let mut run = ExecOutput::default();
        assert!(run.on_frame(&frame("stdout", "resol")).entries.is_empty());
        let step = run.on_frame(&frame("stdout", "ving\nsecond\nthi"));
        assert_eq!(
            step.entries,
            [
                out(Stream::Stdout, "resolving"),
                out(Stream::Stdout, "second")
            ]
        );
        assert_eq!(
            run.on_frame(&frame("stdout", "rd\n")).entries,
            [out(Stream::Stdout, "third")]
        );
    }

    #[test]
    fn a_line_that_rewrites_itself_shows_its_last_state() {
        let mut run = ExecOutput::default();
        for data in ["10%\r", "20", "%\r30%"] {
            assert_eq!(run.on_frame(&frame("stdout", data)), ExecStep::default());
        }
        assert_eq!(run.stdout, "30%");
        let step = run.on_frame(&frame("stdout", "\r100%\r\nab\rc\n"));
        assert_eq!(
            step.entries,
            [out(Stream::Stdout, "100%"), out(Stream::Stdout, "c")]
        );
    }

    #[test]
    fn a_colour_that_ends_after_a_rewrite_takes_no_line_away() {
        for frames in [
            &["50%\r\u{1b}[0m\n"][..],
            &["40%\r50%\r", "\u{1b}", "[0m\n"][..],
            &["40%\r\u{1b}[31m50%\u{1b}[0m\r\n"][..],
            &["40%\r50%\r\u{1b}(B\u{1b}[m\n"][..],
            &["40%\r\u{1b}", "(B50%\n"][..],
        ] {
            let mut run = ExecOutput::default();
            let steps = frames
                .iter()
                .map(|data| run.on_frame(&frame("stdout", data)));
            let shown: Vec<NewEntry> = steps.flat_map(|step| step.entries).collect();
            assert_eq!(shown, [out(Stream::Stdout, "50%")], "{frames:?}");
        }
    }

    #[test]
    fn a_rewrite_that_begins_with_a_sequence_drops_what_stood_there() {
        let mut run = ExecOutput::default();
        for (data, held) in [
            ("40%\r\u{1b}", "40%\r\u{1b}"),
            ("[K", "40%\r\u{1b}[K"),
            ("50%", "\u{1b}[K50%"),
            ("\r\u{1b}[K60%", "\u{1b}[K60%"),
            ("\r\u{1b}[0m", "\u{1b}[K60%\r\u{1b}[0m"),
        ] {
            assert_eq!(run.on_frame(&frame("stdout", data)), ExecStep::default());
            assert_eq!(run.stdout, held);
        }
        assert_eq!(run.flush(), [out(Stream::Stdout, "60%")]);
    }

    #[test]
    fn output_without_a_new_line_is_cut_where_a_line_is_too_long() {
        let mut run = ExecOutput::default();
        let half = "x".repeat(LONGEST_LINE / 2);
        for _ in 0..2 {
            assert_eq!(run.on_frame(&frame("stdout", &half)), ExecStep::default());
        }
        let step = run.on_frame(&frame("stdout", "y"));
        let whole = format!("{half}{half}y");
        assert_eq!(step.entries, [out(Stream::Stdout, &whole)]);
        assert_eq!(run.stdout, "");
    }

    #[test]
    fn stdout_and_stderr_are_kept_apart() {
        let mut run = ExecOutput::default();
        run.on_frame(&frame("stdout", "a"));
        let step = run.on_frame(&frame("stderr", "err\n"));
        assert_eq!(step.entries, [out(Stream::Stderr, "err")]);
        assert_eq!(run.flush(), [out(Stream::Stdout, "a")]);
    }

    #[test]
    fn a_blank_output_line_is_kept() {
        let mut run = ExecOutput::default();
        assert_eq!(run.on_frame(&frame("stdout", "a\n\nb\n")).entries.len(), 3);
    }

    #[test]
    fn terminal_escapes_and_carriage_returns_are_stripped() {
        let mut run = ExecOutput::default();
        let step = run.on_frame(&frame(
            "stdout",
            "\u{1b}[31mred\u{1b}[0m ok\r\n\u{1b}[?25lx\n\u{1b}[12\n",
        ));
        let texts: Vec<_> = step.entries.iter().map(|e| format!("{e:?}")).collect();
        assert!(texts[0].contains("red ok") && !texts[0].contains('\r'));
        assert!(texts[1].contains("\"x\""));
        assert!(
            texts[2].contains("[12"),
            "an incomplete sequence is left alone"
        );
    }

    #[test]
    fn exit_flushes_an_unterminated_line_and_a_clean_exit_adds_nothing() {
        let mut run = ExecOutput::default();
        run.on_frame(&frame("stdout", "tail"));
        let step = run.on_frame(r#"{"type":"exit","code":0,"error":""}"#);
        assert_eq!(step.entries, [out(Stream::Stdout, "tail")]);
        assert!(step.ended);
    }

    #[test]
    fn a_failure_adds_an_error_note_with_the_code() {
        let mut run = ExecOutput::default();
        let step = run.on_frame(r#"{"type":"exit","code":2,"error":"usage"}"#);
        assert_eq!(
            step.entries,
            [NewEntry::Note {
                tone: Tone::Error,
                note: Note::Exit {
                    code: 2,
                    error: "usage".into()
                }
            }]
        );
    }

    #[test]
    fn a_refusal_is_reported_in_the_daemons_words_and_a_dead_daemon_as_plain_text() {
        let refused = ExecOutput::default()
            .on_frame(r#"{"type":"error","status":403,"message":"not available"}"#);
        assert_eq!(
            refused.entries,
            [NewEntry::Note {
                tone: Tone::Error,
                note: Note::Refused {
                    status: 403,
                    message: "not available".into()
                }
            }]
        );
        let down = ExecOutput::default()
            .on_frame(r#"{"type":"error","status":0,"message":"unreachable"}"#);
        assert_eq!(
            down.entries,
            [NewEntry::Note {
                tone: Tone::Error,
                note: Note::Text("unreachable".into())
            }]
        );
        assert!(refused.ended && down.ended);
    }

    #[test]
    fn an_undecodable_frame_is_shown_as_it_came_and_frames_after_the_end_are_ignored() {
        let mut run = ExecOutput::default();
        assert_eq!(
            run.on_frame("garbage").entries,
            [out(Stream::Stdout, "garbage")]
        );
        run.on_frame(r#"{"type":"exit","code":0}"#);
        assert_eq!(
            run.on_frame(&frame("stdout", "late\n")),
            ExecStep::default()
        );
    }

    #[test]
    fn an_abandoned_run_shows_nothing_more() {
        let mut run = ExecOutput::default();
        run.abandon();
        assert_eq!(run.on_frame(&frame("stdout", "x\n")), ExecStep::default());
    }
}
