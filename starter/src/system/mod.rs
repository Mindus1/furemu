//! What differs between Windows and Linux.

#[cfg(windows)]
#[path = "windows.rs"]
mod here;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod here;

pub use here::{language, settings_folder, text_scale};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_answers() {
        assert!(settings_folder().is_absolute());
        assert!((1. ..=2.25).contains(&text_scale()));
    }
}
