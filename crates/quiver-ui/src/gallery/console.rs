use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Corners};

use super::layout::{gid, section};
use crate::{ConsoleCard, ConsoleLine, ConsolePanel, ConsoleStage, LineLook, TextPart, TextTone};

const AROUND_THE_PANEL: f32 = 60.0;
const RADIUS: f32 = 14.0;
const LOOKS: [(&str, LineLook); 4] = [
    ("INFO", LineLook::Plain),
    ("WARN", LineLook::Warning),
    ("ERROR", LineLook::Error),
    ("RUN", LineLook::Command),
];

pub(super) fn page(cx: &App) -> Vec<AnyElement> {
    let lines = LOOKS.map(|(level, look)| line(level, look).into_any_element());
    let opened = line("INFO", LineLook::Plain)
        .details(vec![
            vec![part("{", TextTone::Plain)],
            vec![
                part("  \"took\": ", TextTone::Quiet),
                part("\"1.8s\"", TextTone::Plain),
            ],
            vec![part("}", TextTone::Plain)],
        ])
        .into_any_element();
    let output = ConsoleLine::new(
        gid("g-console-output".into()),
        LineLook::Plain,
        vec![part("2 arrows", TextTone::Plain)],
    );
    let card = ConsoleCard::default().rounded(Corners::all(px(RADIUS)));
    let panel = ConsolePanel::new("g-console-panel", card.clone(), ConsoleStage::OPEN)
        .child(line("INFO", LineLook::Plain));
    let page = div()
        .relative()
        .w_full()
        .h(px(ConsolePanel::HEIGHT + AROUND_THE_PANEL))
        .child(card.measured())
        .child(panel);
    vec![
        section("Console line", lines.into(), cx),
        section(
            "Console line, opened and without cells",
            vec![opened, output.into_any_element()],
            cx,
        ),
        section("Console panel", vec![page.into_any_element()], cx),
    ]
}

fn line(
    level: &'static str,
    look: LineLook,
) -> ConsoleLine {
    let text = vec![
        part("lookup of ", TextTone::Plain),
        part("github.com/char2cs/", TextTone::Quiet),
        part("crowbar", TextTone::Arrow),
        part(" took=", TextTone::Quiet),
        part("1.8s", TextTone::Value),
    ];
    ConsoleLine::new(gid(format!("g-console-{level}")), look, text)
        .time("09:30:03")
        .level(level)
        .source("release")
}

fn part(
    text: &str,
    tone: TextTone,
) -> TextPart {
    TextPart {
        text: text.into(),
        tone,
    }
}
