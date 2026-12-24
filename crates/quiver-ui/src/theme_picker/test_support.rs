use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    point, px, App, Entity, FocusHandle, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels,
    Point, TestAppContext, VisualTestContext,
};
use quiver_theme::gradient::{Backing, SpaceTheme};
use quiver_theme::{Mode, Tokens};

use crate::style::install::install;
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::picker_event::PickerEvent;
use crate::theme_picker::picker_words::PickerWords;

const SETTLED: Duration = Duration::from_secs(1);

pub(crate) struct Opened<'a> {
    pub(crate) picker: Entity<ThemePicker>,
    pub(crate) window: &'a mut VisualTestContext,
    heard: Rc<RefCell<Vec<PickerEvent>>>,
}

fn hear(
    picker: &Entity<ThemePicker>,
    heard: Rc<RefCell<Vec<PickerEvent>>>,
    cx: &mut App,
) {
    cx.subscribe(picker, move |_, event: &PickerEvent, _| {
        heard.borrow_mut().push(event.clone());
    })
    .detach();
}

pub(crate) fn open(
    cx: &mut TestAppContext,
    theme: SpaceTheme,
) -> Opened<'_> {
    open_over(cx, theme, Backing::Opaque)
}

pub(crate) fn open_over(
    cx: &mut TestAppContext,
    theme: SpaceTheme,
    backing: Backing,
) -> Opened<'_> {
    cx.update(|cx| {
        install(
            cx,
            Mode::Light,
            Backing::Opaque,
            &Tokens::neutral(Mode::Light, Backing::Opaque),
        )
    });
    let (picker, window) =
        cx.add_window_view(|_, cx| ThemePicker::new(theme, backing, words(), cx));
    let heard = Rc::new(RefCell::new(Vec::new()));
    window.update(|_, cx| hear(&picker, Rc::clone(&heard), cx));
    window.run_until_parked();
    Opened {
        picker,
        window,
        heard,
    }
}

pub(crate) fn tap(
    key: &str,
    window: &mut VisualTestContext,
) {
    window.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).unwrap();
    window.simulate_event(KeyUpEvent { keystroke });
}

fn words() -> PickerWords {
    PickerWords {
        presets: "Presets".into(),
        strength: "Strength".into(),
        texture: "Texture".into(),
        follow_system: "System".into(),
        light: "Light".into(),
        dark: "Dark".into(),
        add_color: "Add".into(),
        remove_color: "Remove".into(),
        change_harmony: "Harmony".into(),
        previous_presets: "Previous".into(),
        more_presets: "More".into(),
    }
}

pub(crate) fn dots(count: usize) -> SpaceTheme {
    let mut theme = SpaceTheme::default();
    (0..count).for_each(|index| match index {
        0 => theme
            .field_mut()
            .place(quiver_theme::gradient::Point::new(300.0, 171.0)),
        _ => theme.field_mut().add(),
    });
    theme
}

impl Opened<'_> {
    pub(crate) fn theme(&self) -> SpaceTheme {
        self.picker
            .read_with(self.window, |picker, _| picker.theme().clone())
    }

    pub(crate) fn primary(&self) -> Option<(f64, f64)> {
        let at = self.theme().field().dots().first()?.at();
        let rounded = |length: f64| (length * 1000.0).round() / 1000.0;
        Some((rounded(at.x()), rounded(at.y())))
    }

    pub(crate) fn colors(&self) -> Vec<[u8; 3]> {
        let theme = self.theme();
        theme
            .field()
            .dots()
            .iter()
            .map(|dot| dot.color().channels())
            .collect()
    }

    pub(crate) fn events(&self) -> Vec<PickerEvent> {
        self.heard.take()
    }

    pub(crate) fn settle(&mut self) {
        self.window.executor().advance_clock(SETTLED);
        self.window.update(|window, _| window.refresh());
        self.window.run_until_parked();
    }

    pub(crate) fn center(
        &mut self,
        selector: &'static str,
    ) -> Point<Pixels> {
        let bounds = self.window.debug_bounds(selector);
        bounds.expect(selector).center()
    }

    pub(crate) fn in_field(
        &mut self,
        x: f32,
        y: f32,
    ) -> Point<Pixels> {
        let field = self.window.debug_bounds("theme-field").expect("a field");
        field.origin + point(px(x), px(y))
    }

    pub(crate) fn click_at(
        &mut self,
        at: Point<Pixels>,
    ) {
        self.window.simulate_click(at, Modifiers::none());
        self.settle();
    }

    pub(crate) fn click(
        &mut self,
        selector: &'static str,
    ) {
        let at = self.center(selector);
        self.click_at(at);
    }

    pub(crate) fn walk_to(
        &mut self,
        stop: usize,
    ) {
        for _ in 0..stop {
            self.window.update(|window, _| window.focus_next());
            self.window.run_until_parked();
        }
    }

    pub(crate) fn focused(&mut self) -> Option<FocusHandle> {
        self.window.update(|window, cx| window.focused(cx))
    }

    pub(crate) fn has_reached(
        &mut self,
        stop: &'static str,
    ) -> bool {
        self.window.debug_bounds(stop).is_some()
    }

    pub(crate) fn tap(
        &mut self,
        key: &str,
    ) {
        tap(key, self.window);
    }

    pub(crate) fn press(
        &mut self,
        at: Point<Pixels>,
        button: MouseButton,
    ) {
        self.window
            .simulate_mouse_down(at, button, Modifiers::none());
    }

    pub(crate) fn drag_to(
        &mut self,
        at: Point<Pixels>,
    ) {
        self.window
            .simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    }

    pub(crate) fn release(
        &mut self,
        at: Point<Pixels>,
        button: MouseButton,
    ) {
        self.window.simulate_mouse_up(at, button, Modifiers::none());
        self.settle();
    }
}
