//! The window as a user works with it, without a screen.

use super::*;
use crate::testing::Folder;
use crate::texts::Language;
use gpui_kit::base::Root;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{ElementId, TestAppContext, WindowHandle};
use std::path::PathBuf;

thread_local! {
    /// The setting of this computer must not decide whether a test passes.
    pub static TEXT_SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.) };
}

struct Opened {
    window: WindowHandle<Root>,
    shell: Entity<Shell>,
    folder: Folder,
}

/// Opens the window with settings of its own.
fn open(name: &str, size: Size<Pixels>, cx: &mut TestAppContext) -> Opened {
    let folder = Folder::new(name);
    let store = Store::at(folder.write("settings.json", r#"{"language":"english","motion":"off"}"#));
    cx.update(init);
    cx.executor().allow_parking();
    let mut shell = None;
    let window = cx.open_window(size, |window, cx| {
        let session = cx.new(|cx| Session::new(store, cx));
        let view = cx.new(|cx| Shell::new(session, window, cx));
        shell = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    Opened { window, shell: shell.unwrap(), folder }
}

impl Opened {
    fn click(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn go_to(&self, page: &'static str, cx: &mut TestAppContext) {
        let menu = if page == "page-settings" { "settings-menu" } else { "pages-menu" };
        self.click(ElementId::NamedChild(ElementId::from(page).into(), menu.into()), cx);
    }

    fn add(&self, files: Vec<PathBuf>, cx: &mut TestAppContext) {
        self.shell.read_with(cx, |shell, _| shell.files.clone()).update(cx, |files_page, cx| files_page.add(files, cx));
        cx.run_until_parked();
    }

    fn lines(&self, cx: &mut TestAppContext) -> Vec<Option<u64>> {
        self.shell.read_with(cx, |shell, cx| {
            shell.files.read(cx).files.iter().map(|file| file.lines.as_ref().and_then(|lines| lines.as_ref().ok().copied())).collect()
        })
    }

    fn paths(&self, cx: &mut TestAppContext) -> Vec<PathBuf> {
        self.shell.read_with(cx, |shell, cx| shell.files.read(cx).files.iter().map(|file| file.path.clone()).collect())
    }

    /// Whether the job is over, after waiting for that.
    fn finish_job(&self, cx: &mut TestAppContext) {
        for _ in 0..200 {
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
            if !self.shell.read_with(cx, |shell, cx| shell.session.read(cx).is_working()) {
                return;
            }
        }
        panic!("the job doesn't end");
    }
}

#[gpui_kit::test]
fn files_are_counted_with_a_click(cx: &mut TestAppContext) {
    let app = open("count", FIRST_SIZE, cx);
    let file = app.folder.write("two.txt", "one\ntwo\n");
    app.add(vec![file.clone(), file, app.folder.path("gone.txt")], cx);
    assert_eq!(app.lines(cx), [None, None], "the same file is on the list once");
    app.click("start", cx);
    app.finish_job(cx);
    assert_eq!(app.lines(cx), [Some(2), None]);
    app.click("dismiss", cx);
    assert!(app.shell.read_with(cx, |shell, cx| shell.session.read(cx).run.is_none()));
}

#[gpui_kit::test]
fn what_was_removed_comes_back(cx: &mut TestAppContext) {
    let app = open("undo", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", ""), app.folder.write("b.txt", "")], cx);
    app.click("remove-all", cx);
    assert_eq!(app.lines(cx).len(), 0);
    assert_eq!(app.shell.read_with(cx, |shell, _| shell.said()).as_deref(), Some("2\u{A0}files removed from the list"));
    app.click("undo", cx);
    assert_eq!(app.lines(cx).len(), 2);
    assert_eq!(app.shell.read_with(cx, |shell, _| shell.said()), None);
}

#[gpui_kit::test]
fn undo_keeps_what_came_meanwhile(cx: &mut TestAppContext) {
    let app = open("undo-meanwhile", FIRST_SIZE, cx);
    let [a, b, c] = ["a.txt", "b.txt", "c.txt"].map(|name| app.folder.write(name, ""));
    app.add(vec![a.clone(), b.clone()], cx);
    app.click(("remove", 0usize), cx);
    app.add(vec![c.clone()], cx);
    app.click("undo", cx);
    assert_eq!(app.paths(cx), [a, b, c], "and what was removed is where it was");
}

#[gpui_kit::test]
fn a_list_that_is_worked_through_stays_as_it_is(cx: &mut TestAppContext) {
    let app = open("undo-job", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", ""), app.folder.write("b.txt", "")], cx);
    app.click(("remove", 0usize), cx);
    app.shell.update(cx, |shell, cx| {
        shell.files.clone().update(cx, |files, cx| files.start(cx));
    });
    cx.run_until_parked();
    assert_eq!(app.shell.read_with(cx, |shell, _| shell.said()), None, "a job closes the way back");
}

#[gpui_kit::test]
fn keys_go_on_working_when_the_button_with_the_focus_is_gone(cx: &mut TestAppContext) {
    let app = open("lost-focus", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", "")], cx);
    let press = |key: &str, cx: &mut TestAppContext| {
        cx.update_window(app.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    for _ in 0..20 {
        press("tab", cx);
        if cx.update_window(app.window.into(), |_, window, _| window.find("remove-all").focused() == Some(true)).unwrap() {
            break;
        }
    }
    press("enter", cx);
    assert_eq!(app.paths(cx).len(), 0);
    press("ctrl-z", cx);
    assert_eq!(app.paths(cx).len(), 1);
}

#[gpui_kit::test]
fn a_note_goes_by_itself_and_its_undo_with_it(cx: &mut TestAppContext) {
    let app = open("note", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", "")], cx);
    app.click(("remove", 0usize), cx);
    cx.executor().advance_clock(Duration::from_secs(7));
    cx.run_until_parked();
    assert!(app.shell.read_with(cx, |shell, _| shell.said()).is_some(), "it takes a while to decide");
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    app.shell.update(cx, |shell, cx| shell.take_back(cx));
    assert_eq!(app.lines(cx).len(), 0);
}

#[gpui_kit::test]
fn settings_count_at_once(cx: &mut TestAppContext) {
    let app = open("settings-page", FIRST_SIZE, cx);
    app.go_to("page-settings", cx);
    app.click(("appearance", 2usize), cx);
    app.click(("language", 1usize), cx);
    app.shell.read_with(cx, |shell, cx| {
        let settings = &shell.session.read(cx).settings;
        assert_eq!((settings.appearance, settings.language), (Appearance::Dark, Language::German));
        assert!(cx.theme().mode.is_dark());
    });
}

#[gpui_kit::test]
fn closing_the_window_during_a_job_asks(cx: &mut TestAppContext) {
    let app = open("quit", FIRST_SIZE, cx);
    app.add(vec![app.folder.write("a.txt", "one")], cx);
    let may_close = |cx: &mut TestAppContext| {
        cx.update_window(app.window.into(), |_, window, cx| app.shell.update(cx, |shell, cx| shell.may_close(window, cx))).unwrap()
    };
    assert!(may_close(cx), "nothing would be lost");
    cx.update_window(app.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("start", cx);
        app.shell.update(cx, |shell, cx| {
            assert!(!shell.may_close(window, cx));
            assert!(window.has_active_dialog(cx));
            shell.quit_after_job(window, cx);
        });
    })
    .unwrap();
    app.finish_job(cx);
    assert!(cx.windows().is_empty(), "it closes once the job has ended");
}

#[gpui_kit::test]
fn nothing_is_cut_off_in_the_smallest_window(cx: &mut TestAppContext) {
    every_page_fits("smallest", cx);
}

#[gpui_kit::test]
fn nothing_is_cut_off_if_text_is_large(cx: &mut TestAppContext) {
    TEXT_SCALE.set(1.5);
    every_page_fits("large-text", cx);
}

/// Every page, in the smallest window and in every language. A new page belongs in here.
fn every_page_fits(name: &str, cx: &mut TestAppContext) {
    let smallest = SMALLEST.map(|side| side * TEXT_SCALE.get());
    let app = open(name, smallest, cx);
    app.add(vec![app.folder.write(&format!("{}.txt", "a long name ".repeat(12)), "one")], cx);
    for language in Language::ALL {
        let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
        session.update(cx, |session, cx| session.change(|settings| settings.language = language, cx));
        for page in ["page-files", "page-gallery", "page-settings"] {
            app.go_to(page, cx);
            cx.update_window(app.window.into(), |_, window, cx| {
                window.render_frame(cx);
                for element in window.elements() {
                    let (left, right) = (element.bounds().left(), element.bounds().right());
                    assert!(left >= px(0.) && right <= smallest.width, "{language:?}, {page}: {:?} reaches out", element.path());
                }
            })
            .unwrap();
        }
    }
}
