//! The short sentence at the lower edge that says what was done, with the way back. A new one takes the place of the one before.

use super::Shell;
use super::parts::{Motion, ROUND_FLOATING, size};
use gpui_kit::assets::IconName;
use gpui_kit::base::motion::{Presence, Transition};
use gpui_kit::component::button::Button;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FocusHandle, Rems, SharedString, Task, Window, deferred, div, px};
use std::rc::Rc;
use std::time::Duration;

/// How long it can be read, and how long it takes to decide against something.
const STAYS: Duration = Duration::from_secs(5);
const STAYS_WITH_UNDO: Duration = Duration::from_secs(8);
/// A long sentence needs more than that.
const FOR_A_LETTER: Duration = Duration::from_millis(80);
/// Whoever is on it needs it for longer.
const AGAIN: Duration = Duration::from_secs(1);
/// How far it rises when it comes.
const RISE: f32 = 8.;
/// It floats above the foot of a page, never on its main button.
const ABOVE: Rems = size(72.);

type Undo = Rc<dyn Fn(&mut App)>;

/// What is said, and how it is taken back, if it can be.
#[derive(Clone)]
pub struct Said {
    pub text: SharedString,
    pub undo: Option<Undo>,
}

pub(super) struct Note {
    said: Said,
    number: usize,
    is_going: bool,
    is_pointed: bool,
    focus: FocusHandle,
    _waiting: Task<()>,
}

impl Note {
    pub(super) fn has_undo(&self) -> bool {
        self.said.undo.is_some()
    }
}

impl Shell {
    pub(super) fn say(&mut self, said: Said, window: &mut Window, cx: &mut Context<Self>) {
        let least = if said.undo.is_some() { STAYS_WITH_UNDO } else { STAYS };
        let mut stays = least.max(FOR_A_LETTER * said.text.chars().count() as u32);
        let waiting = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(stays).await;
                let is_needed = this.update_in(cx, |this, window, cx| {
                    let is_needed = this.note.as_ref().is_some_and(|note| note.is_pointed || note.focus.contains_focused(window, cx));
                    if !is_needed {
                        this.let_note_go(cx);
                    }
                    is_needed
                });
                if !is_needed.unwrap_or(false) {
                    return;
                }
                stays = AGAIN;
            }
        });
        self.notes += 1;
        let (number, focus) = (self.notes, cx.focus_handle());
        self.note = Some(Note { said, number, is_going: false, is_pointed: false, focus, _waiting: waiting });
        cx.notify();
    }

    pub(super) fn let_note_go(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.note.as_mut().filter(|note| !note.is_going) else { return };
        note.is_going = true;
        let (number, leaves) = (note.number, Motion::Leave.duration(cx));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(leaves).await;
            let _ = this.update(cx, |this, cx| {
                this.note.take_if(|note| note.number == number);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Takes back what was said last, as long as that can be seen.
    pub(super) fn take_back(&mut self, cx: &mut Context<Self>) {
        if let Some(undo) = self.note.as_mut().filter(|note| !note.is_going).and_then(|note| note.said.undo.take()) {
            undo(cx);
            self.let_note_go(cx);
        }
    }

    #[cfg(test)]
    pub(super) fn said(&self) -> Option<SharedString> {
        self.note.as_ref().filter(|note| !note.is_going).map(|note| note.said.text.clone())
    }

    pub(super) fn note(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let note = self.note.as_ref()?;
        let motion = if note.is_going { Motion::Leave } else { Motion::Enter };
        let seen = Presence::new(SharedString::from(format!("note-{}", note.number)), !note.is_going)
            .transition(Transition::new(motion.duration(cx)))
            .sample(window, cx)
            .progress;
        let texts = self.session.read(cx).texts();
        let undo = note.said.undo.as_ref().map(|_| {
            let undo = Button::new("undo").outline().icon(IconName::Undo2).label(texts.undo);
            undo.flex_none().tooltip(texts.undo_key).on_click(cx.listener(|this, _, _, cx| this.take_back(cx)))
        });
        let sheet = h_flex()
            .id("note")
            .track_focus(&note.focus)
            .occlude()
            .max_w(size(560.))
            .min_h(size(50.))
            .pl_4()
            .pr(px(if undo.is_some() { 8. } else { 16. }))
            .py_2()
            .gap_4()
            .rounded(ROUND_FLOATING)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            // It lies above the page without darkening it, so it needs one.
            .shadow_lg()
            .opacity(seen)
            .on_hover(cx.listener(|this, is_over: &bool, _, _| this.note.iter_mut().for_each(|note| note.is_pointed = *is_over)))
            // A screen reader says it without going there.
            .child(LiveRegion::new(("said", note.number), note.said.text.clone()).min_w_0())
            .children(undo);
        let place = div().absolute().left_0().right_0().bottom(ABOVE).mb(px(-RISE * (1. - seen))).flex().justify_center().px_4();
        Some(deferred(place.child(sheet)))
    }
}
