use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};

use super::layout::{gid, row, section};
use super::state::Gallery;
use crate::{
    Chip, CodeField, Input, InputLook, NumberField, Select, SelectLook, SelectOption, Slider,
    Switch,
};

const FIELD: f32 = 260.0;
const CODE_LENGTH: usize = 6;
const CHOICES: [&str; 3] = ["Auto", "Manual", "Running"];
const LOOKS: [SelectLook; 3] = [SelectLook::Setting, SelectLook::Dialog, SelectLook::Version];

pub(super) fn page(
    gallery: &mut Gallery,
    cx: &mut Context<Gallery>,
) -> Vec<AnyElement> {
    vec![
        section("Input", vec![row("dialog", inputs(gallery), cx)], cx),
        section(
            "NumberField",
            vec![row("setting", numbers(gallery, cx), cx)],
            cx,
        ),
        section("Switch", vec![row("states", switches(gallery, cx), cx)], cx),
        section("Slider", vec![row("states", sliders(gallery, cx), cx)], cx),
        section(
            "Select",
            vec![row("setting, dialog, version", selects(gallery, cx), cx)],
            cx,
        ),
        section("Chip", vec![row("choices", chips(gallery, cx), cx)], cx),
    ]
}

fn inputs(gallery: &Gallery) -> Vec<AnyElement> {
    let boxed = |input: Input| div().w(px(FIELD)).child(input).into_any_element();
    vec![
        boxed(Input::new("g-input", &gallery.text)),
        boxed(Input::new("g-input-invalid", &gallery.text).invalid(true)),
        boxed(Input::new("g-input-disabled", &gallery.text).disabled(true)),
        Input::new("g-input-setting", &gallery.text)
            .look(InputLook::Setting)
            .into_any_element(),
        Input::new("g-input-row", &gallery.text)
            .look(InputLook::Row)
            .into_any_element(),
        Input::new("g-input-row-number", &gallery.text)
            .look(InputLook::RowNumber)
            .into_any_element(),
        CodeField::new("g-code", &gallery.code, CODE_LENGTH).into_any_element(),
    ]
}

fn numbers(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let latency = NumberField::new("g-latency")
        .value(gallery.latency)
        .range(0., 10000.)
        .step(50.)
        .hint("ms")
        .on_change(cx.processor(|this, value, _, cx| {
            this.latency = value;
            cx.notify();
        }));
    vec![latency.into_any_element()]
}

fn switches(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let live = Switch::new("g-switch")
        .checked(gallery.is_switched_on)
        .on_change(cx.processor(|this, is_on, _, cx| {
            this.is_switched_on = is_on;
            cx.notify();
        }));
    vec![
        live.into_any_element(),
        Switch::new("g-switch-disabled")
            .checked(true)
            .disabled(true)
            .into_any_element(),
    ]
}

fn sliders(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let boxed = |slider: Slider| div().w(px(FIELD)).child(slider).into_any_element();
    let live = Slider::new("g-slider")
        .value(gallery.slider)
        .step(5.)
        .on_change(cx.processor(|this, value, _, cx| {
            this.slider = value;
            cx.notify();
        }));
    vec![
        boxed(live),
        boxed(Slider::new("g-slider-disabled").value(60.).disabled(true)),
    ]
}

fn selects(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let select = |look: SelectLook| {
        Select::new(gid(format!("g-select-{look:?}")))
            .look(look)
            .options(vec![
                SelectOption::new("stable", "Stable"),
                SelectOption::new("nightly", "Nightly"),
            ])
            .value(Some(gallery.channel.clone()))
            .on_change(cx.processor(|this, value, _, cx| {
                this.channel = value;
                cx.notify();
            }))
            .into_any_element()
    };
    LOOKS.map(select).into()
}

fn chips(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let chips = CHOICES.iter().enumerate().map(|(index, name)| {
        Chip::new(gid(format!("g-chip-{name}")), *name)
            .selected(gallery.choice == index)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.choice = index;
                cx.notify();
            }))
            .into_any_element()
    });
    chips.collect()
}
