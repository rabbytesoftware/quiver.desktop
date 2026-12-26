use gpui::prelude::*;
use gpui::{div, list, px, AnyElement, App, Context, Pixels, Window};
use quiver_platform::clock::offset_ms;
use quiver_state::console::{
    ConsoleEntry, EntryText, NewEntry, PartTone, RowLook, RowPart, Selected, Stream, Support, Tone,
};
use quiver_state::i18n::en::console as words;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, ConsoleLine, ConsolePanel, LineLook, TextPart, TextTone};

use super::opened::Opened;
use super::ConsoleDock;

const PADDING_Y: f32 = 4.0;
const NONE_PADDING_X: f32 = 16.0;
const NONE_PADDING_Y: f32 = 40.0;
const NONE_TEXT: f32 = 12.5;

impl ConsoleDock {
    pub(super) fn log(
        &mut self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.shown_selection = self.selected(cx);
        let head = self.drawn.first().filter(|_| self.is_selecting());
        self.log.follow(&self.controller.state, head);
        self.drawn.forget();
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
        self.with_pointer(div(), cx)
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
        let text = self.text_of(entry, cx);
        let (id, label) = (format!("console.line.{}", entry.id), text.row.text());
        let probe = probe(id.clone(), Kind::Text, label, true, kind_of(&entry.body));
        let line = line_of(entry.id, text, self.shown_selection)
            .drawn_as(entry.id, self.drawn.clone())
            .corner(px(ConsolePanel::INNER_RADIUS));
        let line = match &entry.body {
            NewEntry::Log(_) => {
                let entry = entry.id;
                line.on_press(cx.listener(move |dock, _, _, cx| dock.press_line(entry, cx)))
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

    pub(super) fn text_of(
        &self,
        entry: &ConsoleEntry,
        cx: &App,
    ) -> EntryText {
        let opened = self.controller.state.expanded_id;
        EntryText::of(entry, opened, offset_ms, &self.app.read(cx).translator)
    }

    pub(super) fn open_line(
        &mut self,
        id: u64,
        cx: &mut Context<Self>,
    ) {
        let before = self.controller.state.expanded_id;
        self.controller.state.toggle_expanded(id);
        self.keep_under_the_pointer(id, before, cx);
    }

    pub(super) fn put_back(
        &mut self,
        opened: Opened,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.controller.state;
        let is_open = std::mem::replace(&mut state.expanded_id, opened.before);
        self.measure_others(opened.line, [is_open, opened.before]);
        let head = opened.head.and_then(|(entry, by)| {
            let index = self.controller.state.index_of(entry)?;
            Some((index, by))
        });
        if let Some((index, by)) = head {
            self.log.begin_within(index, by);
        }
        self.pressed = None;
        self.log.keep_place();
        cx.notify();
    }

    fn keep_under_the_pointer(
        &mut self,
        id: u64,
        open_before: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.controller.state.index_of(id) else {
            return;
        };
        let stood = self.log.below_the_head(index).unwrap_or_default();
        self.measure_others(id, [open_before, self.controller.state.expanded_id]);
        if stood <= px(0.0) {
            self.log.begin_at(index);
        }
        self.pressed = Some((id, stood.max(px(0.0))));
        self.log.keep_place();
        cx.notify();
    }

    fn measure_others(
        &self,
        pressed: u64,
        changed: [Option<u64>; 2],
    ) {
        let others = changed.into_iter().flatten().filter(|id| *id != pressed);
        for index in others.filter_map(|id| self.controller.state.index_of(id)) {
            self.log.measure_again(index);
        }
    }
}

fn line_of(
    entry: u64,
    text: EntryText,
    selected: Option<Selected>,
) -> ConsoleLine {
    let pieces = selected.map(|selected| {
        let of_the_line = selected.within(entry, &text.text());
        text.within_pieces(&of_the_line)
    });
    let row = text.row;
    let details = text.details.into_iter().map(text_parts).collect();
    ConsoleLine::new(
        ("console-line", entry),
        look_of(row.look),
        text_parts(row.parts),
    )
    .time(row.time)
    .level(row.chip)
    .source(row.source)
    .details(details)
    .selected(pieces.unwrap_or_default())
}

fn text_parts(parts: Vec<RowPart>) -> Vec<TextPart> {
    parts.into_iter().map(text_part).collect()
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
