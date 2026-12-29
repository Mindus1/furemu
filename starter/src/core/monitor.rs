//! What a running job tells about itself, and how it is stopped. The window reads it, the job writes it.

use super::error::{Error, Result};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Default)]
pub struct Monitor {
    cancelled: AtomicBool,
    whole: AtomicU64,
    done: AtomicU64,
}

impl Monitor {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// A job asks this often enough that nobody waits long after a click on "Cancel".
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() { Err(Error::Cancelled) } else { Ok(()) }
    }

    pub fn set_whole(&self, whole: u64) {
        self.whole.store(whole, Ordering::Relaxed);
    }

    pub fn advance(&self, by: u64) {
        self.done.fetch_add(by, Ordering::Relaxed);
    }

    /// From 0 to 1. A file that has grown meanwhile doesn't lead beyond that.
    pub fn progress(&self) -> f32 {
        let whole = self.whole.load(Ordering::Relaxed).max(1);
        (self.done.load(Ordering::Relaxed) as f32 / whole as f32).min(1.)
    }
}
