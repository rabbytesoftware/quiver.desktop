use gpui::SharedString;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BarNumbers {
    pub percent: Option<SharedString>,
    pub stage: SharedString,
    pub kept_end: Option<SharedString>,
    pub step: Option<SharedString>,
    pub speed: Option<SharedString>,
    pub time_left: Option<SharedString>,
    pub size: Option<SharedString>,
}

impl BarNumbers {
    fn without_time_left(self) -> Self {
        Self {
            time_left: None,
            ..self
        }
    }

    fn without_speed(self) -> Self {
        Self {
            speed: None,
            ..self
        }
    }

    fn without_size(self) -> Self {
        Self { size: None, ..self }
    }

    pub(super) fn that_fit(
        self,
        room: f32,
        width_of: impl Fn(&Self) -> f32,
    ) -> Self {
        let mut shown = self;
        for leave_out in [
            Self::without_time_left,
            Self::without_speed,
            Self::without_size,
        ] {
            if width_of(&shown) <= room {
                return shown;
            }
            shown = leave_out(shown);
        }
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EACH: f32 = 10.0;

    fn width_of(numbers: &BarNumbers) -> f32 {
        let BarNumbers {
            percent,
            stage: _,
            kept_end: _,
            step,
            speed,
            time_left,
            size,
        } = numbers;
        let others = [percent, step, speed, time_left, size];
        let shown = others.into_iter().flatten().count() + 1;
        shown as f32 * EACH
    }

    #[test]
    fn the_time_goes_first_then_the_speed_then_the_size() {
        let all = BarNumbers {
            percent: Some("27%".into()),
            stage: "Downloading".into(),
            kept_end: None,
            step: Some("2/4 - Unpacking".into()),
            speed: Some("3.4 MB/s".into()),
            time_left: Some("39 s left".into()),
            size: Some("47.2 MB of 176.2 MB".into()),
        };
        let without_time = BarNumbers {
            time_left: None,
            ..all.clone()
        };
        let without_speed = BarNumbers {
            speed: None,
            ..without_time.clone()
        };
        let without_size = BarNumbers {
            size: None,
            ..without_speed.clone()
        };
        for (room, expected) in [
            (60.0, &all),
            (59.0, &without_time),
            (50.0, &without_time),
            (49.0, &without_speed),
            (39.0, &without_size),
            (0.0, &without_size),
        ] {
            assert_eq!(&all.clone().that_fit(room, width_of), expected, "{room}");
        }
    }
}
