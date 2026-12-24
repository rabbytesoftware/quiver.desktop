use gpui::{ParentElement, SharedString};
use quiver_state::domain::InferenceConfidence;
use quiver_state::tile::{
    build_tile, PlatformFamily, PlatformMark, TileArt, TileBadge, TileBadgeKind, TileInput,
    TileModel,
};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ArrowIcon, Badge, BadgeTone, GlyphKind, Level, System, TileArt as Art};

use crate::model::AppModel;

pub fn art(model: &TileModel) -> Art {
    let (drawn, banner) = match &model.art {
        TileArt::Banner { url, drawn } => (drawn, Some(SharedString::from(url.clone()))),
        TileArt::Drawn(drawn) => (drawn, None),
    };
    let (name, publisher) = (
        drawn.name.clone(),
        drawn.publisher.clone().unwrap_or_default(),
    );
    Art::new(name, publisher, drawn.initial.clone(), f32::from(drawn.hue))
        .banner(banner)
        .icon(model.icon.clone().map(Into::into))
}

pub fn icon_of(card: &TileInput) -> ArrowIcon {
    art(&build_tile(card)).arrow_icon()
}

pub(super) fn badge(
    model: &TileModel,
    page: &str,
    app: &AppModel,
) -> Option<Badge> {
    let shown = model.badge.as_ref()?;
    let label = words(shown, app);
    let id = format!("tile.{page}.badge");
    let reported = probe(id.clone(), Kind::Other, label.clone(), true, "");
    let badge = Badge::new(label).child(reported);
    let Some(glyph) = glyph(&shown.kind) else {
        return Some(badge);
    };
    let tone = match glyph {
        GlyphKind::NeedsAttention => BadgeTone::Attention,
        _ => BadgeTone::Plain,
    };
    let glyph_id = SharedString::from(format!("{id}-glyph"));
    Some(badge.tone(tone).glyph(glyph_id, glyph))
}

fn words(
    badge: &TileBadge,
    app: &AppModel,
) -> String {
    match &badge.kind {
        TileBadgeKind::Custom(text) => text.clone(),
        _ => badge.label().map(|key| app.t(key)).unwrap_or_default(),
    }
}

fn glyph(kind: &TileBadgeKind) -> Option<GlyphKind> {
    match kind {
        TileBadgeKind::Running => Some(GlyphKind::Running),
        TileBadgeKind::NeedsAttention => Some(GlyphKind::NeedsAttention),
        TileBadgeKind::Update => Some(GlyphKind::UpdateAvailable),
        TileBadgeKind::Updating
        | TileBadgeKind::Stopping
        | TileBadgeKind::Uninstalling
        | TileBadgeKind::Installing
        | TileBadgeKind::Working => Some(GlyphKind::Busy),
        TileBadgeKind::Installed
        | TileBadgeKind::NotInstalled
        | TileBadgeKind::Job(_)
        | TileBadgeKind::Custom(_) => None,
    }
}

pub(super) fn level(confidence: InferenceConfidence) -> Level {
    match confidence {
        InferenceConfidence::Low => Level::Low,
        InferenceConfidence::Medium => Level::Medium,
        InferenceConfidence::High => Level::High,
    }
}

pub(super) fn systems(marks: &[PlatformMark]) -> (Vec<System>, Option<System>) {
    let own = marks.iter().find(|mark| mark.is_host);
    let all = marks.iter().map(|mark| system(mark.family)).collect();
    (all, own.map(|mark| system(mark.family)))
}

pub fn system(family: PlatformFamily) -> System {
    match family {
        PlatformFamily::Linux => System::Linux,
        PlatformFamily::MacOs => System::MacOs,
        PlatformFamily::Windows => System::Windows,
    }
}
