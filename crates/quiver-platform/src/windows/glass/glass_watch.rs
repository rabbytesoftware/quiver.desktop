use std::sync::Arc;

use windows::Foundation::TypedEventHandler;
use windows::UI::ViewManagement::UISettings;

use super::glass_now;
use crate::behind_windows::Glass;
use crate::{Error, Result};

pub struct GlassWatch {
    settings: UISettings,
    effects: i64,
    colors: i64,
}

impl GlassWatch {
    pub fn told_to(tell: impl Fn(Glass) + Send + Sync + 'static) -> Result<Self> {
        let settings = UISettings::new().map_err(failed)?;
        let tell = Arc::new(tell);
        let tell_again = tell.clone();
        let effects = settings
            .AdvancedEffectsEnabledChanged(&TypedEventHandler::new(move |_, _| {
                tell(glass_now());
                Ok(())
            }))
            .map_err(failed)?;
        let colors = settings
            .ColorValuesChanged(&TypedEventHandler::new(move |_, _| {
                tell_again(glass_now());
                Ok(())
            }))
            .map_err(failed)?;
        Ok(Self {
            settings,
            effects,
            colors,
        })
    }
}

impl Drop for GlassWatch {
    fn drop(&mut self) {
        let effects = self
            .settings
            .RemoveAdvancedEffectsEnabledChanged(self.effects);
        let colors = self.settings.RemoveColorValuesChanged(self.colors);
        if let Err(error) = effects.and(colors) {
            log::warn!("{}", failed(error));
        }
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::Glass(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watch_can_be_set_and_taken_away() {
        let watch = GlassWatch::told_to(|_| {});
        assert!(watch.is_ok());
        drop(watch);
    }
}
