//! The window: title bar and sidebar are one frame, and the page is a sheet that lies on it.

mod files;
mod gallery;
mod job_bar;
mod note;
mod parts;
mod session;
mod settings;
#[cfg(test)]
mod tests;

use crate::settings::{Appearance, Motion, Store};
use files::FilesPage;
use gallery::GalleryPage;
use gpui_kit::assets::IconName;
use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::sidebar::{Sidebar, SidebarItem as _, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode, ThemeSet};
use gpui_kit::component::{ActiveTheme as _, TitleBar, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Bounds, Context, Entity, FocusHandle, Image, ImageFormat, KeyBinding, Overflow, Pixels, Size, Window, WindowBounds,
    WindowOptions, div, img, px, size,
};
use job_bar::JobBar;
use note::Note;
use parts::{BODY, REM, SIDEBAR, SMALL};
use session::{Event, Session};
use settings::SettingsPage;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const FIRST_SIZE: Size<Pixels> = size(px(980.), px(680.));
/// The tests look at every page in it. It is larger if text is, because nothing on a page fits in less.
const SMALLEST: Size<Pixels> = size(px(880.), px(560.));

gpui_kit::actions!(hinagata, [TakeBack, OpenSettings, ShowFiles, ChooseFiles]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Files,
    Gallery,
    Settings,
}

pub struct Shell {
    session: Entity<Session>,
    page: Page,
    files: Entity<FilesPage>,
    gallery: Entity<GalleryPage>,
    settings: Entity<SettingsPage>,
    job_bar: Entity<JobBar>,
    logo: Arc<Image>,
    /// What was said last, and how much was said so far.
    note: Option<Note>,
    notes: usize,
    focus: FocusHandle,
    /// The user wants to quit as soon as the job has cleaned up.
    is_quitting: bool,
}

/// Runs the app until its window is closed.
pub fn run() {
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(|cx| {
        init(cx);
        let screen = cx.primary_display().map_or(FIRST_SIZE, |display| display.bounds().size);
        let smallest = SMALLEST.map(|side| side * text_scale()).min(&screen);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, FIRST_SIZE.max(&smallest), cx))),
            window_min_size: Some(smallest),
            // A Linux desktop finds name and icon with it.
            app_id: Some("io.github.ferrichrome.hinagata".into()),
            ..TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            window.set_window_title("Hinagata");
            let session = cx.new(|cx| Session::new(store(), cx));
            cx.new(|cx| Shell::new(session, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// A script that looks at the window brings a home of its own, so that it never touches the user's.
fn store() -> Store {
    #[cfg(feature = "driver")]
    if let Some(home) = std::env::var_os("HINAGATA_HOME") {
        return Store::at(std::path::PathBuf::from(home).join("settings.json"));
    }
    Store::in_app_data()
}

fn init(cx: &mut App) {
    gpui_kit::init(cx);
    load_theme(cx);
    // A field that has the focus takes what it knows before that.
    cx.bind_keys([
        KeyBinding::new("ctrl-z", TakeBack, Some("Hinagata")),
        KeyBinding::new("ctrl-o", ChooseFiles, Some("Hinagata")),
        KeyBinding::new("ctrl-1", ShowFiles, Some("Hinagata")),
        KeyBinding::new("ctrl-,", OpenSettings, Some("Hinagata")),
    ]);
}

/// How much larger the user wants text, from 1 on. It is read at the start, like the kit reads the theme.
fn text_scale() -> f32 {
    #[cfg(test)]
    return tests::TEXT_SCALE.get();
    #[cfg(not(test))]
    crate::system::text_scale()
}

/// Puts our colors in the place of the usual light and dark ones.
fn load_theme(cx: &mut App) {
    let set: ThemeSet = serde_json::from_str(include_str!("../../themes/hinagata.json")).expect("the theme is part of the app");
    let scale = text_scale();
    Theme::update(cx, |theme| {
        theme.motion.duration_fast = Duration::from_millis(150);
        theme.motion.duration_normal = Duration::from_millis(200);
        theme.motion.duration_slow = Duration::from_millis(250);
        for mut config in set.themes {
            config.font_size = Some(REM * scale);
            config.mono_font_size = Some(13. * scale);
            // The kit has one color for what is chosen and for what is under the pointer. Its menus and quiet buttons are about the
            // pointer, and that stays neutral. What is chosen takes its tint from the sidebar, see `parts::chosen_ground`.
            config.colors.accent = config.colors.secondary_hover.clone();
            if config.mode.is_dark() {
                theme.dark_theme = Rc::new(config);
            } else {
                theme.light_theme = Rc::new(config);
            }
        }
    });
}

fn apply_appearance(appearance: Appearance, cx: &mut App) {
    match appearance {
        Appearance::System => Theme::sync_system_appearance(None, cx),
        Appearance::Light => Theme::change(ThemeMode::Light, None, cx),
        Appearance::Dark => Theme::change(ThemeMode::Dark, None, cx),
    }
}

/// Everything that moves asks GPUI, which only knows what the system wants.
fn apply_motion(motion: Motion, cx: &mut App) {
    let preference = match motion {
        Motion::System => ReduceMotionPreference::System,
        Motion::On => ReduceMotionPreference::Allow,
        Motion::Off => ReduceMotionPreference::Reduce,
    };
    set_reduce_motion_preference(preference, cx);
}

impl Shell {
    fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |this, session, cx| {
            // A list that is being worked through can't change, so the way back is closed.
            if session.read(cx).is_working() && this.note.as_ref().is_some_and(Note::has_undo) {
                this.let_note_go(cx);
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&session, window, |this, _, event: &Event, window, cx| match event {
            Event::Ended if this.is_quitting => window.remove_window(),
            Event::Settings => this.apply_settings(cx),
            Event::Say(said) => this.say(said.clone(), window, cx),
            Event::Counted(_) | Event::Ended => {}
        })
        .detach();
        cx.observe_window_appearance(window, |this, _, cx| this.apply_settings(cx)).detach();
        cx.observe_window_activation(window, |_, _, cx| cx.notify()).detach();
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| this.update(cx, |this, cx| this.may_close(window, cx)).unwrap_or(true));
        // Keys work before anything was clicked, and after the thing that had the focus is gone.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, |this, window, cx| {
            // A dialog looks after its own.
            if !window.has_active_dialog(cx) {
                this.focus.focus(window, cx);
            }
        })
        .detach();
        let this = Self {
            page: Page::Files,
            files: cx.new(|cx| FilesPage::new(session.clone(), cx)),
            gallery: cx.new(|cx| GalleryPage::new(window, cx)),
            settings: cx.new(|cx| SettingsPage::new(session.clone(), cx)),
            job_bar: cx.new(|cx| JobBar::new(session.clone(), cx)),
            logo: Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/title.png").to_vec())),
            session,
            note: None,
            notes: 0,
            focus,
            is_quitting: false,
        };
        this.apply_settings(cx);
        #[cfg(feature = "driver")]
        if let Some(files) = std::env::var_os("HINAGATA_FILES") {
            // A script can click, but it can't drop files.
            let files = std::env::split_paths(&files).filter(|file| file.is_file()).collect();
            this.files.update(cx, |page, cx| page.add(files, cx));
        }
        this
    }

    fn apply_settings(&self, cx: &mut Context<Self>) {
        let settings = self.session.read(cx).settings.clone();
        apply_appearance(settings.appearance, cx);
        apply_motion(settings.motion, cx);
        gpui_kit::component::set_locale(settings.language.tag());
        cx.notify();
    }

    /// Closing the window during a job asks first.
    fn may_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.session.read(cx).is_working() {
            return true;
        }
        if self.is_quitting || window.has_active_dialog(cx) {
            return false;
        }
        let texts = self.session.read(cx).texts();
        let this = cx.weak_entity();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let this = this.clone();
            dialog
                .title(texts.quit_title)
                .description(texts.quit_text)
                .show_cancel(true)
                .cancel_text(texts.quit_keep)
                .ok_text(texts.quit_confirm)
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    let _ = this.update(cx, |this, cx| this.quit_after_job(window, cx));
                    true
                })
        });
        false
    }

    fn quit_after_job(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_quitting = true;
        if self.session.read(cx).is_working() {
            self.session.update(cx, |session, cx| session.cancel(cx));
        } else {
            window.remove_window();
        }
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    fn sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let texts = self.session.read(cx).texts();
        let item = |page: Page, id: &'static str, label: &'static str, icon: IconName| {
            let mut item = SidebarMenuItem::new(label).id(id).icon(icon).active(self.page == page);
            // The kit clips a row, and with it the ring of the focus around it. The words in it are cut off by themselves.
            item.style().overflow.x = Some(Overflow::Visible);
            item.on_click(cx.listener(move |this, _, _, cx| this.show(page, cx)))
        };
        let mut pages = SidebarMenu::new().child(item(Page::Files, "page-files", texts.files, IconName::Files));
        if cfg!(debug_assertions) {
            pages = pages.child(item(Page::Gallery, "page-gallery", texts.parts, IconName::Shapes));
        }
        let settings = SidebarMenu::new().child(item(Page::Settings, "page-settings", texts.settings, IconName::Settings));
        // Not in the list that the kit has between the two, which would cut off the ring at its sides. A few pages needn't scroll.
        let pages = v_flex().w_full().child(pages.render("pages-menu", window, cx));
        let settings = v_flex().w_full().child(settings.render("settings-menu", window, cx));
        Sidebar::<SidebarMenu>::new("sidebar").collapsible(false).w(SIDEBAR).header(pages).footer(settings)
    }

    fn page(&self) -> AnyView {
        match self.page {
            Page::Files => self.files.clone().into(),
            Page::Gallery => self.gallery.clone().into(),
            Page::Settings => self.settings.clone().into(),
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // As the system does it: the window that has the keys says so.
        let color = if window.is_window_active() { cx.theme().foreground } else { cx.theme().muted_foreground };
        let name = div().text_size(SMALL).text_color(color).child("Hinagata");
        let title = h_flex().gap_2().child(img(self.logo.clone()).size(px(18.))).child(name);
        let note = self.note(window, cx);
        let sheet = v_flex()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .border_t_1()
            .border_l_1()
            .border_color(cx.theme().border)
            .rounded_tl(cx.theme().radius_lg)
            .bg(cx.theme().background)
            // The note floats above the page, but never on the bar of a job.
            .child(div().relative().flex_1().min_h_0().child(self.page()).children(note))
            .child(self.job_bar.clone());
        v_flex()
            .size_full()
            .key_context("Hinagata")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &TakeBack, _, cx| this.take_back(cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.show(Page::Settings, cx)))
            .on_action(cx.listener(|this, _: &ShowFiles, _, cx| this.show(Page::Files, cx)))
            .on_action(cx.listener(|this, _: &ChooseFiles, window, cx| this.files.update(cx, |files, cx| files.choose(window, cx))))
            .bg(cx.theme().sidebar)
            .text_color(cx.theme().foreground)
            .text_size(BODY)
            .child(TitleBar::new().bg(cx.theme().title_bar).child(title).on_close_window(cx.listener(|this, _, window, cx| {
                // Only Linux has this button from the kit. It doesn't ask the system, which would ask us.
                if this.may_close(window, cx) {
                    window.remove_window();
                }
            })))
            .child(h_flex().flex_1().min_h_0().items_start().child(self.sidebar(window, cx)).child(sheet))
    }
}
