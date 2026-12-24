use std::time::Instant;

use gpui::{point, size, Bounds, Pixels, Size};

use crate::motion::flights::aloft::Aloft;
use crate::motion::flights::landing::Landing;
use crate::motion::flights::trip::Trip;
use crate::motion::glide::Glide;

const START: f32 = 0.0;
const END: f32 = 1.0;

pub(super) struct UnderWay {
    trip: Trip,
    window: Option<Size<Pixels>>,
    glide: Option<Glide>,
    share: f32,
    landing: Option<Landing>,
}

impl UnderWay {
    pub fn new(trip: Trip) -> Self {
        Self {
            trip,
            window: None,
            glide: None,
            share: START,
            landing: None,
        }
    }

    pub fn at(
        self,
        now: Instant,
        window: Size<Pixels>,
    ) -> Option<Self> {
        let Some(begun_in) = self.window else {
            return Some(Self {
                window: Some(window),
                ..self
            });
        };
        let glide = self.glide.unwrap_or_else(|| {
            let mut glide = Glide::resting(START);
            glide.go_to(END, self.trip.way.pace(), now);
            glide
        });
        if !glide.is_running(now) || begun_in != window {
            return None;
        }
        Some(Self {
            glide: Some(glide),
            share: glide.value(now),
            landing: None,
            ..self
        })
    }

    pub fn is_headed_for(
        &self,
        place: &str,
    ) -> bool {
        self.trip.to == place
    }

    pub fn is_on_its_course(&self) -> bool {
        self.window.is_some()
    }

    pub fn find_landing(
        &mut self,
        landing: Landing,
    ) {
        self.landing = Some(landing).filter(Landing::is_in_view);
    }

    pub fn aloft(&self) -> Option<Aloft> {
        let landing = self.landing.filter(|_| self.is_on_its_course())?;
        Some(Aloft {
            bounds: between(self.trip.from, landing.bounds, self.share),
            view: landing.view,
            share: self.share,
            draw: self.trip.draw.clone(),
        })
    }
}

fn between(
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
    share: f32,
) -> Bounds<Pixels> {
    let side = |from: Pixels, to: Pixels| from + (to - from) * share;
    Bounds {
        origin: point(
            side(from.origin.x, to.origin.x),
            side(from.origin.y, to.origin.y),
        ),
        size: size(
            side(from.size.width, to.size.width),
            side(from.size.height, to.size.height),
        ),
    }
}
