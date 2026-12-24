//! The component gallery: every component in every state the app uses, light and dark.
//!
//! `QUIVER_GALLERY_MODE=dark` and `QUIVER_GALLERY_PAGE=<name>` pick the initial view (screenshots).

mod actions;
mod forms;
mod layout;
mod navigation;
mod overlays;
mod pictures;
mod progress;
mod sidebar;
mod state;
mod steps_through;
mod tiles;

use layout::gid;
use state::{Gallery, Page};

use gpui::prelude::*;
use gpui::{
    div, px, size, App, AppContext, Application, Bounds, Context, FontWeight, Window, WindowBounds,
    WindowOptions,
};
use quiver_theme::{window_backing, FontFamily, Mode, Tokens, TypeScale};

use crate::style::theme::{install, window_root, ActiveQuiver};
use crate::{assets, install_menu, Button, ButtonSize};
use steps_through::StepsThrough;

impl Render for Gallery {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = cx.quiver().palette;
        let body = match self.page {
            Page::Actions => actions::page(cx),
            Page::Forms => forms::page(self, cx),
            Page::Navigation => navigation::page(self, cx),
            Page::Overlays => overlays::page(self, cx),
            Page::Pictures => pictures::page(cx),
            Page::Progress => progress::page(self, cx),
            Page::Sidebar => sidebar::page(self, cx),
            Page::Tiles => tiles::page(cx),
        };
        let toggle = if self.mode == Mode::Dark {
            "Light mode"
        } else {
            "Dark mode"
        };
        let tabs = Page::ALL.iter().map(|(page, name)| {
            let page = *page;
            Button::new(gid(format!("g-page-{name}")))
                .disabled(self.page == page)
                .size(ButtonSize::Small)
                .label(*name)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.pane)
            .text_color(p.foreground)
            .font_family(FontFamily::Sans.family())
            .text_size(px(TypeScale::BODY))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(20.))
                    .h(px(48.))
                    .flex_none()
                    .border_b_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .mr(px(12.))
                            .child("quiver-ui gallery"),
                    )
                    .children(tabs)
                    .child(div().flex_1())
                    .child(
                        Button::new("g-mode")
                            .size(ButtonSize::Small)
                            .label(toggle)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.mode = if this.mode == Mode::Dark {
                                    Mode::Light
                                } else {
                                    Mode::Dark
                                };
                                install(
                                    cx,
                                    this.mode,
                                    window_backing(),
                                    &Tokens::neutral(this.mode, window_backing()),
                                );
                                window.refresh();
                            })),
                    ),
            )
            .child(
                div()
                    .id("g-scroll")
                    .debug_selector(|| self.page.name().into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(20.))
                    .py(px(16.))
                    .flex()
                    .flex_col()
                    .children(body),
            )
    }
}

/// Registers font files (TTF/OTF bytes) with the text system. Call once at start-up, before any window.
pub fn load_fonts(
    cx: &mut App,
    fonts: Vec<std::borrow::Cow<'static, [u8]>>,
) {
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("quiver-ui: could not load fonts: {err}");
    }
}

/// Opens the gallery window and runs the app loop until it closes. `fonts` are registered first.
pub fn run_gallery(fonts: Vec<std::borrow::Cow<'static, [u8]>>) {
    let mode = if std::env::var("QUIVER_GALLERY_MODE").is_ok_and(|m| m == "dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    Application::new()
        .with_assets(assets())
        .run(move |cx: &mut App| {
            load_fonts(cx, fonts);
            install(
                cx,
                mode,
                window_backing(),
                &Tokens::neutral(mode, window_backing()),
            );
            install_menu(cx, StepsThrough);
            cx.activate(true);
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(|cx| Gallery::new(mode, window, cx));
                    window_root(view, window, cx)
                },
            );
            if opened.is_err() {
                cx.quit();
            }
        });
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn every_page_draws_in_both_modes(cx: &mut TestAppContext) {
        for mode in [Mode::Light, Mode::Dark] {
            cx.update(|cx| {
                install(
                    cx,
                    mode,
                    window_backing(),
                    &Tokens::neutral(mode, window_backing()),
                )
            });
            let (gallery, cx) = cx.add_window_view(|window, cx| Gallery::new(mode, window, cx));
            for (page, name) in Page::ALL {
                gallery.update(cx, |gallery, cx| {
                    gallery.page = page;
                    cx.notify();
                });
                cx.run_until_parked();
                assert!(cx.debug_bounds(name).is_some(), "{name} in {mode:?}");
            }
        }
    }
}
