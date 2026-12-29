//! What all pages share: the settings, the job, and what is said to the user.

use super::note::Said;
use crate::core::error::Result;
use crate::core::lines::count;
use crate::core::monitor::Monitor;
use crate::settings::{Settings, Store};
use crate::texts::Texts;
use gpui_kit::{AppContext as _, Context, EventEmitter, Task};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// How often the window looks at a running job.
const REFRESH: Duration = Duration::from_millis(100);

pub enum Event {
    /// The settings are others than before. The window applies them.
    Settings,
    Say(Said),
    /// The files of the job and their lines.
    Counted(Vec<(PathBuf, Result<u64>)>),
    /// The job is over, however it went.
    Ended,
}

/// The running or the last job.
pub struct Run {
    pub monitor: Arc<Monitor>,
    /// Nothing while it works, then all lines together.
    pub outcome: Option<Result<u64>>,
    _work: Task<()>,
}

pub struct Session {
    pub settings: Settings,
    pub run: Option<Run>,
    store: Store,
}

impl EventEmitter<Event> for Session {}

impl Session {
    pub fn new(store: Store, cx: &mut Context<Self>) -> Self {
        // Whoever changes something and quits at once expects it to be there next time.
        cx.on_app_quit(|this, cx| {
            let store = this.store.clone();
            cx.background_spawn(async move { store.write() })
        })
        .detach();
        Self { settings: store.load(), run: None, store }
    }

    pub fn texts(&self) -> &'static Texts {
        self.settings.language.texts()
    }

    /// Changes count at once and are written behind the scenes.
    pub fn change(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let before = self.settings.clone();
        change(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.store.keep(self.settings.clone());
        let store = self.store.clone();
        cx.background_spawn(async move { store.write() }).detach();
        cx.emit(Event::Settings);
        cx.notify();
    }

    pub fn is_working(&self) -> bool {
        self.run.as_ref().is_some_and(|run| run.outcome.is_none())
    }

    pub fn start(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.is_working() || files.is_empty() {
            return;
        }
        let monitor = Arc::new(Monitor::default());
        let counting = cx.background_spawn({
            let monitor = monitor.clone();
            async move { count(&files, &monitor).map(|lines| files.into_iter().zip(lines).collect::<Vec<_>>()) }
        });
        // Dropping the task of the window stops the looking, not the job. `cancel` does that.
        let looking = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;
                if this.update(cx, |this, cx| (cx.notify(), this.is_working()).1).is_ok_and(|is_working| is_working) {
                    continue;
                }
                return;
            }
        });
        let work = cx.spawn(async move |this, cx| {
            let counted = counting.await;
            drop(looking);
            let _ = this.update(cx, |this, cx| this.end(counted, cx));
        });
        self.run = Some(Run { monitor, outcome: None, _work: work });
        cx.notify();
    }

    fn end(&mut self, counted: Result<Vec<(PathBuf, Result<u64>)>>, cx: &mut Context<Self>) {
        let Some(run) = &mut self.run else { return };
        run.outcome = Some(match counted {
            Ok(counted) => {
                let lines = counted.iter().filter_map(|(_, lines)| lines.as_ref().ok()).sum();
                cx.emit(Event::Counted(counted));
                Ok(lines)
            }
            Err(error) => Err(error),
        });
        cx.emit(Event::Ended);
        cx.notify();
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = &self.run {
            run.monitor.cancel();
            cx.notify();
        }
    }

    /// Puts the result of the last job away.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if !self.is_working() {
            self.run = None;
            cx.notify();
        }
    }
}
