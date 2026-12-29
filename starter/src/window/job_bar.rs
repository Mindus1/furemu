//! The running or the last job, at the foot of every page. The user can go on working above it.

use super::parts::{SMALL, Tone, icon_button, note};
use super::session::{Run, Session};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, Window, div};

pub struct JobBar(Entity<Session>);

impl JobBar {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self(session)
    }

    fn running(&self, run: &Run, cx: &Context<Self>) -> Div {
        let (texts, is_cancelled) = (self.0.read(cx).texts(), run.monitor.is_cancelled());
        // Not finished before it is finished.
        let percent = (run.monitor.progress() * 100.).min(99.).floor();
        let cancel = Button::new("cancel").outline().small().label(texts.cancel).disabled(is_cancelled);
        let cancel = cancel.on_click(cx.listener(|this, _, _, cx| this.0.update(cx, |session, cx| session.cancel(cx))));
        let what = if is_cancelled { texts.cancelling } else { texts.counting };
        let line = h_flex().gap_4().child(div().flex_1().min_w_0().truncate().child(what)).child(format!("{percent}\u{A0}%")).child(cancel);
        v_flex().gap_2().child(line).child(Progress::new("progress").small().value(percent).accessibility_label(what))
    }

    fn ended(&self, cx: &Context<Self>, lines: Option<u64>) -> Div {
        let texts = self.0.read(cx).texts();
        let (tone, text) = match lines {
            Some(lines) => (Tone::Good, (texts.done)(lines)),
            None => (Tone::Neutral, texts.cancelled.into()),
        };
        let close = icon_button("dismiss", IconName::X, texts.close);
        let close = close.on_click(cx.listener(|this, _, _, cx| this.0.update(cx, |session, cx| session.dismiss(cx))));
        h_flex().gap_4().child(div().flex_1().min_w_0().child(note(tone, text, cx))).child(close)
    }
}

impl Render for JobBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.0.read(cx);
        let state = session.run.as_ref().map(|run| match &run.outcome {
            None => self.running(run, cx),
            Some(outcome) => self.ended(cx, outcome.as_ref().ok().copied()),
        });
        let theme = cx.theme();
        let bar = |state| v_flex().flex_none().w_full().px_6().py_4().border_t_1().border_color(theme.border).text_size(SMALL).child(state);
        div().flex_none().w_full().children(state.map(bar))
    }
}
