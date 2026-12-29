//! The page with the files: an empty page, a list, and the job that is started from it.

use super::note::Said;
use super::parts::{Tone, drop_zone, icon_button, mono, muted, note, page, page_head, rows, scrolled};
use super::session::{Event, Session};
use crate::core::error::Result;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, ExternalPaths, ScrollHandle, Window, div};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, PartialEq, Debug)]
pub struct File {
    pub path: PathBuf,
    /// How the last job ended for it.
    pub lines: Option<Result<u64>>,
}

pub struct FilesPage {
    session: Entity<Session>,
    pub files: Vec<File>,
    scroll: ScrollHandle,
}

impl FilesPage {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&session, |this, _, event: &Event, cx| {
            if let Event::Counted(counted) = event {
                for file in &mut this.files {
                    file.lines = counted.iter().find(|(path, _)| *path == file.path).map(|(_, lines)| lines.clone()).or(file.lines.take());
                }
                cx.notify();
            }
        })
        .detach();
        Self { session, files: Vec::new(), scroll: ScrollHandle::new() }
    }

    /// While a list is being worked through, nothing on it changes.
    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working()
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        for path in paths {
            if !self.files.iter().any(|file| file.path == path) {
                self.files.push(File { path, lines: None });
            }
        }
        cx.notify();
    }

    pub fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The dialog of the system runs beside the window, which goes on working.
        let picked = rfd::AsyncFileDialog::new().set_parent(window).pick_files();
        cx.spawn(async move |this, cx| {
            let paths = picked.await.unwrap_or_default().iter().map(|file| file.path().to_path_buf()).collect();
            let _ = this.update(cx, |this, cx| this.add(paths, cx));
        })
        .detach();
    }

    /// Takes files off the list at once and offers the way back, instead of asking first.
    pub fn keep(&mut self, keeps: impl Fn(&File) -> bool, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let gone: Vec<_> = self.files.iter().cloned().enumerate().filter(|(_, file)| !keeps(file)).collect();
        self.files.retain(keeps);
        let removed = gone.len();
        let this = cx.weak_entity();
        let undo = Rc::new(move |cx: &mut gpui_kit::App| {
            let _ = this.update(cx, |this, cx| {
                // Back to where they were. What was added meanwhile stays.
                for (index, file) in &gone {
                    if !this.files.iter().any(|other| other.path == file.path) {
                        this.files.insert((*index).min(this.files.len()), file.clone());
                    }
                }
                cx.notify();
            });
        });
        self.session.update(cx, |session, cx| {
            let text = (session.texts().removed)(removed as u64).into();
            cx.emit(Event::Say(Said { text, undo: Some(undo) }));
        });
        cx.notify();
    }

    pub fn start(&mut self, cx: &mut Context<Self>) {
        let files = self.files.iter().map(|file| file.path.clone()).collect();
        self.session.update(cx, |session, cx| session.start(files, cx));
    }

    fn row(&self, index: usize, file: &File, cx: &Context<Self>) -> Div {
        let texts = self.session.read(cx).texts();
        let name = file.path.file_name().unwrap_or(file.path.as_os_str()).to_string_lossy().into_owned();
        let state = match &file.lines {
            None => muted(file.path.parent().unwrap_or(&file.path).display().to_string(), cx).truncate(),
            Some(Ok(lines)) => note(Tone::Good, (texts.line_count)(*lines), cx),
            Some(Err(error)) => note(Tone::Bad, texts.error(error), cx),
        };
        let path = file.path.clone();
        let remove = icon_button(("remove", index), IconName::X, (texts.remove)(&name))
            .disabled(self.is_locked(cx))
            .on_click(cx.listener(move |this, _, _, cx| this.keep(|file| file.path != path, cx)));
        h_flex()
            .items_start()
            .gap_4()
            .child(v_flex().flex_1().min_w_0().gap_1().child(mono(("file", index), name, cx)).child(state))
            .child(remove)
    }
}

impl Render for FilesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (texts, is_locked) = (self.session.read(cx).texts(), self.is_locked(cx));
        let choose = Button::new("choose-files").label(texts.choose_files).disabled(is_locked);
        let choose = choose.on_click(cx.listener(|this, _, window, cx| this.choose(window, cx)));
        let page = page()
            .id("files")
            // On the whole page, so that nobody has to aim.
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| this.add(dropped.paths().to_vec(), cx)));
        if self.files.is_empty() {
            let zone = drop_zone(texts.drop_files, texts.drop_hint, choose.primary(), cx);
            return page.child(page_head(texts.files, "", div(), cx)).child(zone);
        }
        let clear = Button::new("remove-all").ghost().label(texts.remove_all).disabled(is_locked);
        let clear = clear.on_click(cx.listener(|this, _, _, cx| this.keep(|_| false, cx)));
        let start = Button::new("start").primary().label(texts.start).disabled(is_locked);
        let start = start.on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let list = rows(self.files.iter().enumerate().map(|(index, file)| self.row(index, file, cx)), cx);
        let head =
            page_head(texts.files, (texts.file_count)(self.files.len() as u64), h_flex().gap_2().child(clear).child(choose.outline()), cx);
        page.child(head).child(scrolled("file-list", &self.scroll, list)).child(h_flex().flex_none().justify_end().child(start))
    }
}
