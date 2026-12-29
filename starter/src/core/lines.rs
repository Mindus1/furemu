//! Counts lines. It stands for the work of a real app: slow, in the background, with progress, and it can be cancelled.

use super::error::Result;
use super::monitor::Monitor;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// As much as is read at once, and between two looks at "Cancel".
const PIECE: usize = 64 * 1024;

/// The lines of each file, or why they couldn't be counted. One bad file doesn't stop the others.
pub fn count(files: &[PathBuf], monitor: &Monitor) -> Result<Vec<Result<u64>>> {
    monitor.set_whole(files.iter().filter_map(|file| file.metadata().ok()).map(|about| about.len()).sum());
    let counted = files.iter().map(|file| lines(file, monitor)).collect();
    monitor.check()?;
    Ok(counted)
}

fn lines(path: &Path, monitor: &Monitor) -> Result<u64> {
    let mut file = File::open(path)?;
    let mut piece = vec![0; PIECE];
    let (mut lines, mut last) = (0, b'\n');
    loop {
        monitor.check()?;
        let read = file.read(&mut piece)?;
        let Some(end) = piece[..read].last() else { break };
        last = *end;
        lines += piece[..read].iter().filter(|byte| **byte == b'\n').count() as u64;
        monitor.advance(read as u64);
    }
    // The last line counts without a line break, too.
    Ok(lines + u64::from(last != b'\n'))
}

#[cfg(test)]
mod tests {
    use super::super::error::Error;
    use super::*;
    use crate::testing::Folder;

    #[test]
    fn lines_are_counted_with_and_without_a_break_at_the_end() {
        let folder = Folder::new("lines");
        for (text, expected) in [("", 0), ("one", 1), ("one\n", 1), ("one\ntwo", 2), ("\n\n", 2)] {
            let file = folder.write("file.txt", text);
            assert_eq!(count(&[file], &Monitor::default()), Ok(vec![Ok(expected)]), "{text:?}");
        }
    }

    #[test]
    fn a_missing_file_does_not_stop_the_others() {
        let folder = Folder::new("missing");
        let files = [folder.path("gone.txt"), folder.write("there.txt", "one\ntwo\n")];
        let monitor = Monitor::default();
        assert_eq!(count(&files, &monitor), Ok(vec![Err(Error::NotFound), Ok(2)]));
        assert_eq!(monitor.progress(), 1.);
    }

    #[test]
    fn a_cancelled_job_has_no_result() {
        let folder = Folder::new("cancelled");
        let monitor = Monitor::default();
        monitor.cancel();
        assert_eq!(count(&[folder.write("file.txt", "one")], &monitor), Err(Error::Cancelled));
    }
}
