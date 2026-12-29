//! Every piece of `parts` and the kit's own, side by side. Only in debug builds: to look at them, not for the user, so its words
//! aren't in `texts`.

use super::parts::{
    ROUND_FLOATING, SMALL, Tone, bar, card, heading, icon_button, mono, muted, note, page, page_head, removing, rows, scrolled, segments,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, Hsla, ScrollHandle, Window, div};

pub struct GalleryPage {
    field: Entity<InputState>,
    scroll: ScrollHandle,
}

impl GalleryPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { field: cx.new(|cx| InputState::new(window, cx).placeholder("Placeholder")), scroll: ScrollHandle::new() }
    }

    fn colors(cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let all: [(&str, Hsla); 14] = [
            ("page", t.background),
            ("frame", t.sidebar),
            ("card", t.group_box),
            ("popover", t.popover),
            ("muted", t.muted),
            ("line", t.border),
            ("edge", t.input),
            ("chosen", t.accent),
            ("primary", t.primary),
            ("ring", t.ring),
            ("good", t.success),
            ("warning", t.warning),
            ("bad", t.danger),
            ("text", t.foreground),
        ];
        let swatch = |(name, color): (&'static str, Hsla)| {
            let field = div().h_10().w_full().rounded(t.radius).border_1().border_color(t.border).bg(color);
            v_flex().w_20().gap_1().child(field).child(muted(name, cx))
        };
        h_flex().flex_wrap().gap_3().children(all.map(swatch))
    }

    fn buttons(cx: &Context<Self>) -> Div {
        h_flex()
            .flex_wrap()
            .gap_2()
            .child(Button::new("primary").primary().label("Primary"))
            .child(Button::new("outline").outline().label("Outline"))
            .child(Button::new("ghost").ghost().label("Ghost"))
            .child(removing(Button::new("removing"), cx).label("Remove"))
            .child(Button::new("danger").danger().label("Delete for good"))
            .child(Button::new("disabled").primary().label("Disabled").disabled(true))
            .child(Button::new("busy").outline().label("Busy").loading(true))
            .child(icon_button("icon", IconName::FolderOpen, "Open folder"))
    }

    fn controls(&self, cx: &Context<Self>) -> Div {
        let choice = segments("segments", "A choice", ["One", "Two", "Three"], 0, |_, _, _| {}, cx);
        h_flex()
            .flex_wrap()
            .gap_4()
            .child(choice)
            .child(Switch::new("switch").checked(true).accessibility_label("Switch"))
            .child(Checkbox::new("checkbox").checked(true).label("Checkbox"))
            .child(Input::new(&self.field).w_48().aria_label("A field"))
            .child(mono("mono", "C:\\Paths and codes.txt", cx))
    }

    fn states(cx: &Context<Self>) -> Div {
        let row = |tone: Tone| h_flex().child(note(tone, format!("{tone:?}: a sentence with its sign"), cx));
        rows([Tone::Good, Tone::Warning, Tone::Bad, Tone::Neutral].map(row), cx)
    }

    fn waiting(cx: &Context<Self>) -> Div {
        let skeleton = v_flex().gap_2().child(bar(280., 14.)).child(bar(180., 14.));
        let floating = div().px_4().py_3().rounded(ROUND_FLOATING).border_1().border_color(cx.theme().border).bg(cx.theme().popover);
        let floating = floating.shadow_lg().text_size(SMALL).child("What floats has a shadow");
        v_flex()
            .gap_4()
            .child(Progress::new("bar").value(64.).accessibility_label("Progress"))
            .child(h_flex().gap_6().child(skeleton).child(floating).child(card(cx).w_auto().p_4().child("A card")))
    }
}

impl Render for GalleryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = |name: &'static str, body: Div| v_flex().gap_3().child(heading(name)).child(body);
        let content = v_flex()
            .gap_6()
            .child(part("Colors", Self::colors(cx)))
            .child(part("Buttons", Self::buttons(cx)))
            .child(part("Controls", self.controls(cx)))
            .child(part("States", Self::states(cx)))
            .child(part("Waiting and floating", Self::waiting(cx)));
        page().child(page_head("Parts", "only in debug builds", div(), cx)).child(scrolled("gallery", &self.scroll, content))
    }
}
