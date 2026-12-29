//! Everything that can be set. It counts at once, so there is no button to save it.

use super::parts::{READABLE, heading, page, page_head, scrolled, segments};
use super::session::Session;
use crate::settings::{Appearance, Motion, Settings};
use crate::texts::Language;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, ScrollHandle, Window, div};

const APPEARANCES: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];
const MOTIONS: [Motion; 3] = [Motion::System, Motion::On, Motion::Off];

pub struct SettingsPage {
    session: Entity<Session>,
    scroll: ScrollHandle,
}

impl SettingsPage {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self { session, scroll: ScrollHandle::new() }
    }

    fn choice<T: Copy + PartialEq + 'static, const N: usize>(
        &self,
        id: &'static str,
        label: &'static str,
        all: [(T, &'static str); N],
        chosen: T,
        set: fn(&mut Settings, T),
        cx: &App,
    ) -> Div {
        let session = self.session.clone();
        let index = all.iter().position(|(value, _)| *value == chosen).unwrap_or(0);
        let choose = move |index: usize, _: &mut Window, cx: &mut App| {
            session.update(cx, |session, cx| session.change(|settings| set(settings, all[index].0), cx));
        };
        let group = segments(id, label, all.map(|(_, name)| name), index, choose, cx);
        v_flex().gap_2().child(heading(label)).child(h_flex().child(group))
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let (texts, settings) = (session.texts(), &session.settings);
        let named = |index| texts.appearances[index];
        let appearances = std::array::from_fn::<_, 3, _>(|index| (APPEARANCES[index], named(index)));
        let motions = std::array::from_fn::<_, 3, _>(|index| (MOTIONS[index], texts.motions[index]));
        let languages = Language::ALL.map(|language| (language, language.name()));
        let content = v_flex()
            .max_w(READABLE)
            .gap_6()
            .child(self.choice("language", texts.language, languages, settings.language, |settings, it| settings.language = it, cx))
            .child(self.choice(
                "appearance",
                texts.appearance,
                appearances,
                settings.appearance,
                |settings, it| settings.appearance = it,
                cx,
            ))
            .child(self.choice("motion", texts.motion, motions, settings.motion, |settings, it| settings.motion = it, cx));
        page().child(page_head(texts.settings, "", div(), cx)).child(scrolled("settings-list", &self.scroll, content))
    }
}
