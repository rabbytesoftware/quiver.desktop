use objc2_app_kit::NSAppearanceCustomization as _;
use raw_window_handle::HasWindowHandle;
use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial, NSVisualEffectState};

use super::host_view::HostView;
use super::tone::appearance_of;
use crate::{Error, Result, Tone};

const BLUR_VIEW_TAG: isize = 91_376_254;

pub fn frost_window(
    window: &impl HasWindowHandle,
    tone: Tone,
) -> Result<()> {
    let content = HostView::of(window)
        .and_then(|view| view.window())
        .and_then(|window| window.contentView())
        .map(HostView::wrapping)
        .ok_or_else(|| Error::Blur("the window has no content view".to_owned()))?;
    if content.view().viewWithTag(BLUR_VIEW_TAG).is_none() {
        apply_vibrancy(
            &content,
            NSVisualEffectMaterial::HudWindow,
            Some(NSVisualEffectState::Active),
            None,
        )
        .map_err(|error| Error::Blur(error.to_string()))?;
    }
    let blur = content
        .view()
        .viewWithTag(BLUR_VIEW_TAG)
        .ok_or_else(|| Error::Blur("the blur view is missing".to_owned()))?;
    blur.setAppearance(appearance_of(tone).as_deref());
    Ok(())
}
