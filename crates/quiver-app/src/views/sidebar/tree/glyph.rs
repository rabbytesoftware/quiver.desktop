use gpui::prelude::*;
use gpui::{div, App, Div, SharedString};
use quiver_state::arrow_details::StatusGlyph as State;
use quiver_state::namespace::bare_namespace;
use quiver_state::sidebar::ArrowRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, GlyphKind, StatusGlyph};

fn drawn(state: State) -> Option<(GlyphKind, &'static str)> {
    match state {
        State::Busy => Some((GlyphKind::Busy, "busy")),
        State::Downloading => Some((GlyphKind::Downloading, "downloading")),
        State::DownloadAtRest => Some((GlyphKind::DownloadAtRest, "download-at-rest")),
        State::Running => Some((GlyphKind::Running, "running")),
        State::NeedsAttention => Some((GlyphKind::NeedsAttention, "needs-attention")),
        State::UpdateAvailable => Some((GlyphKind::UpdateAvailable, "update-available")),
        State::Ready | State::Inactive => None,
    }
}

pub(super) fn glyph(
    arrow: &ArrowRow,
    cx: &App,
) -> Option<Div> {
    let (kind, name) = drawn(arrow.glyph())?;
    let namespace = &arrow.entry.namespace;
    let id = format!("sidebar.row.{}.glyph", bare_namespace(namespace));
    let drawn = StatusGlyph::new(SharedString::from(format!("glyph.{namespace}")), kind);
    let drawn = match kind {
        GlyphKind::NeedsAttention => drawn.color(cx.quiver().palette.dot_attention),
        GlyphKind::Busy
        | GlyphKind::Downloading
        | GlyphKind::DownloadAtRest
        | GlyphKind::Running
        | GlyphKind::UpdateAvailable => drawn,
    };
    let glyph =
        div()
            .relative()
            .flex_none()
            .child(drawn)
            .child(probe(id, Kind::Other, name, true, ""));
    Some(glyph)
}
