use gpui::{point, size, Bounds, Pixels, SharedString, Size};

use crate::motion::flights::aloft::Aloft;
use crate::motion::flights::flight_way::FlightWay;
use crate::motion::flights::landing::Landing;
use crate::motion::flights::place::Place;
use crate::motion::flights::standing::Standing;
use crate::motion::flights::trip::{DrawFn, Trip};
use crate::motion::glide::Glide;
use crate::motion::moment::Moment;

const START: f32 = 0.0;
const END: f32 = 1.0;

pub(super) struct UnderWay {
    from: Landing,
    draw: DrawFn,
    to: Place,
    way: FlightWay,
    window: Option<Size<Pixels>>,
    glide: Option<Glide>,
    share: f32,
    landing: Option<Landing>,
    lands_on: Option<SharedString>,
}

impl UnderWay {
    pub fn new(
        from: &Standing,
        trip: Trip,
    ) -> Self {
        Self {
            from: from.landing,
            draw: from.draw.clone(),
            to: trip.to,
            way: trip.way,
            window: None,
            glide: None,
            share: START,
            landing: None,
            lands_on: None,
        }
    }

    pub fn at(
        self,
        now: Moment,
        window: Size<Pixels>,
    ) -> Option<Self> {
        let pace = self.way.pace();
        if now.share_of(pace.span, &now) >= END {
            return None;
        }
        let Some(begun_in) = self.window else {
            return Some(Self {
                window: Some(window),
                ..self
            });
        };
        let glide = self.glide.unwrap_or_else(|| {
            let mut glide = Glide::resting(START);
            glide.go_to(END, pace, now);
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

    pub fn is_awaited_at(
        &self,
        name: &str,
        bounds: Bounds<Pixels>,
    ) -> bool {
        let is_its_own = self.lands_on.as_ref().is_some_and(|perch| perch == name);
        let is_there = self.landing.is_some_and(|landing| landing.bounds == bounds);
        is_its_own && is_there && self.is_on_its_course()
    }

    fn is_on_its_course(&self) -> bool {
        self.window.is_some()
    }

    pub fn may_land_at(
        &self,
        place: &Place,
    ) -> bool {
        self.is_on_its_course() && self.to.is_like(place)
    }

    fn can_land_on(
        &self,
        standing: &Standing,
    ) -> bool {
        let landing = &standing.landing;
        let is_seen = match self.way {
            FlightWay::Outward => landing.is_in_view(),
            FlightWay::Back => landing.is_wholly_in_view(),
        };
        let chosen = self.lands_on.as_ref();
        let is_chosen = chosen.is_none_or(|name| *name == standing.name);
        is_seen && is_chosen && self.may_land_at(&standing.place)
    }

    pub fn settle(
        &mut self,
        standing: &[Standing],
    ) {
        let able = || {
            standing
                .iter()
                .filter(|standing| self.can_land_on(standing))
        };
        let exact = able().find(|standing| standing.place == self.to);
        let Some(chosen) = exact.or_else(|| able().next()) else {
            return;
        };
        self.landing = Some(chosen.landing);
        self.lands_on = Some(chosen.name.clone());
    }

    pub fn aloft(&self) -> Option<Aloft> {
        let landing = self.landing.filter(|_| self.is_on_its_course())?;
        Some(Aloft {
            bounds: between(self.from.bounds, landing.bounds, self.share),
            view: landing.view,
            share: self.share,
            looks: [self.from.look, landing.look],
            draw: self.draw.clone(),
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
