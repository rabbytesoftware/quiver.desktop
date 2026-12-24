use gpui::prelude::*;
use gpui::{div, list, px, AnyElement, Context, Pixels, Window};
use quiver_platform::clock::offset_ms;
use quiver_state::console::{
    json_lines, ConsoleEntry, ConsoleRow, JsonLine, LogRecord, NewEntry, PartTone, RowLook,
    RowPart, Stream, Support, Tone,
};
use quiver_state::i18n::en::console as words;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, ConsoleLine, LineLook, TextPart, TextTone};

use super::ConsoleDock;

const PADDING_Y: f32 = 4.0;
const NONE_PADDING_X: f32 = 16.0;
const NONE_PADDING_Y: f32 = 40.0;
const NONE_TEXT: f32 = 12.5;
const INDENT: &str = "  ";

impl ConsoleDock {
    pub(super) fn log(
        &mut self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.log.follow(&self.controller.state);
        self.hold_what_was_pressed(cx);
        let state = &self.controller.state;
        let (lines, running) = (state.entries.len(), self.controller.running());
        let count = format!("{lines} lines, {running} running");
        let lines = match state.support {
            Support::Unsupported => self.no_console(cx),
            Support::Unknown | Support::Supported => {
                list(self.log.state(), cx.processor(Self::row))
                    .size_full()
                    .into_any_element()
            }
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(lines)
            .child(probe("console.output", Kind::Text, "output", true, count))
            .into_any_element()
    }

    fn no_console(
        &self,
        cx: &Context<Self>,
    ) -> AnyElement {
        div()
            .px(px(NONE_PADDING_X))
            .py(px(NONE_PADDING_Y))
            .flex()
            .justify_center()
            .text_size(px(NONE_TEXT))
            .text_color(cx.quiver().palette.muted_foreground)
            .child(self.app.read(cx).t(words::UNSUPPORTED))
            .into_any_element()
    }

    fn row(
        &mut self,
        index: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = &self.controller.state;
        let Some(entry) = state.entries.get(index) else {
            return div().into_any_element();
        };
        let row = ConsoleRow::of(&entry.body, offset_ms, &self.app.read(cx).translator);
        let (id, label) = (format!("console.line.{}", entry.id), row.text());
        let probe = probe(id.clone(), Kind::Text, label, true, kind_of(&entry.body));
        let line = line_of(entry, row);
        let line = match &entry.body {
            NewEntry::Log(record) => {
                let details = match state.expanded_id == Some(entry.id) {
                    true => json_of(record),
                    false => Vec::new(),
                };
                let entry = entry.id;
                line.details(details)
                    .on_press(cx.listener(move |dock, _, _, cx| dock.open_line(entry, cx)))
            }
            _ => line,
        };
        let (is_first, is_last) = (index == 0, index + 1 == state.entries.len());
        div()
            .debug_selector(|| id)
            .relative()
            .when(is_first, |row| row.pt(px(PADDING_Y)))
            .when(is_last, |row| row.pb(px(PADDING_Y)))
            .child(line)
            .child(probe)
            .into_any_element()
    }

    fn hold_what_was_pressed(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(pressed) = self.pressed.take() else {
            return;
        };
        let dock = cx.entity();
        cx.defer(move |cx| dock.update(cx, |dock, cx| dock.hold(pressed, cx)));
    }

    fn hold(
        &mut self,
        (id, stood): (u64, Pixels),
        cx: &mut Context<Self>,
    ) {
        let state = &self.controller.state;
        let Some(index) = state.index_of(id) else {
            return;
        };
        let is_open = state.expanded_id == Some(id);
        self.log.put(index, |room_below| match is_open {
            true => stood.min(room_below).max(px(0.0)),
            false => stood,
        });
        cx.notify();
    }

    fn open_line(
        &mut self,
        id: u64,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.controller.state;
        let Some(index) = state.index_of(id) else {
            return;
        };
        let stood = self.log.below_the_head(index).unwrap_or_default();
        let open_before = state.expanded_id.filter(|open| *open != id);
        state.toggle_expanded(id);
        if let Some(before) = open_before.and_then(|open| state.index_of(open)) {
            self.log.measure_again(before);
        }
        if stood <= px(0.0) {
            self.log.begin_at(index);
        }
        self.pressed = Some((id, stood.max(px(0.0))));
        self.log.keep_place();
        cx.notify();
    }
}

fn line_of(
    entry: &ConsoleEntry,
    row: ConsoleRow,
) -> ConsoleLine {
    let text = row.parts.into_iter().map(text_part).collect();
    ConsoleLine::new(("console-line", entry.id), look_of(row.look), text)
        .time(row.time)
        .level(row.chip)
        .source(row.source)
}

fn look_of(look: RowLook) -> LineLook {
    match look {
        RowLook::Plain => LineLook::Plain,
        RowLook::Warning => LineLook::Warning,
        RowLook::Error => LineLook::Error,
        RowLook::Command => LineLook::Command,
    }
}

fn text_part(part: RowPart) -> TextPart {
    let tone = match part.tone {
        PartTone::Plain => TextTone::Plain,
        PartTone::Quiet => TextTone::Quiet,
        PartTone::Value => TextTone::Value,
        PartTone::Arrow => TextTone::Arrow,
    };
    TextPart {
        text: part.text,
        tone,
    }
}

fn json_of(record: &LogRecord) -> Vec<Vec<TextPart>> {
    let mut fields: Vec<_> = json_lines(record).into_iter().map(json_line).collect();
    let but_the_last = fields.len().saturating_sub(1);
    for field in &mut fields[..but_the_last] {
        field.push(plain(","));
    }
    let mut lines = vec![vec![plain("{")]];
    lines.extend(fields);
    lines.push(vec![plain("}")]);
    lines
}

fn json_line(line: JsonLine) -> Vec<TextPart> {
    let key = TextPart {
        text: format!("{INDENT}\"{}\": ", line.key),
        tone: TextTone::Quiet,
    };
    vec![key, plain(line.value)]
}

fn plain(text: impl Into<String>) -> TextPart {
    TextPart {
        text: text.into(),
        tone: TextTone::Plain,
    }
}

fn kind_of(entry: &NewEntry) -> String {
    match entry {
        NewEntry::Log(record) => format!("log:{}", record.level.name()),
        NewEntry::Raw(_) => "raw".into(),
        NewEntry::Cmd { .. } => "cmd".into(),
        NewEntry::Out { stream, .. } => match stream {
            Stream::Stdout => "out:stdout".into(),
            Stream::Stderr => "out:stderr".into(),
        },
        NewEntry::Note { tone, .. } => match tone {
            Tone::Info => "note:info".into(),
            Tone::Ok => "note:ok".into(),
            Tone::Error => "note:error".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use quiver_state::console::LogLevel;

    use super::*;

    #[test]
    fn an_opened_line_reads_as_json() {
        let record = LogRecord {
            seq: 1,
            iso: "t".into(),
            level: LogLevel::Info,
            component: String::new(),
            msg: "hi".into(),
            fields: Vec::new(),
        };
        let lines: Vec<String> = json_of(&record)
            .into_iter()
            .map(|line| line.into_iter().map(|part| part.text).collect())
            .collect();
        assert_eq!(
            lines,
            [
                "{",
                "  \"time\": \"t\",",
                "  \"level\": \"info\",",
                "  \"msg\": \"hi\"",
                "}"
            ]
        );
    }
}
