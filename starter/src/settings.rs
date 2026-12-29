//! What the app remembers. It never stops the app when something is wrong with it.

use crate::system;
use crate::texts::Language;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// Whether things move.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    #[default]
    System,
    On,
    Off,
}

/// Fields that a file lacks get their default, so that older files stay useful.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub appearance: Appearance,
    pub motion: Motion,
}

impl Default for Settings {
    fn default() -> Self {
        Self { language: Language::from_tag(&system::language()), appearance: Appearance::default(), motion: Motion::default() }
    }
}

/// The settings on the disk. The newest ones win, however many threads are writing.
#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    newest: Arc<Mutex<Settings>>,
    /// Whoever writes has it, so that the last one writes the newest.
    writing: Arc<Mutex<()>>,
}

impl Store {
    pub fn in_app_data() -> Self {
        Self::at(system::settings_folder().join("settings.json"))
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path, newest: Arc::default(), writing: Arc::default() }
    }

    pub fn load(&self) -> Settings {
        let read = std::fs::read(&self.path).ok().and_then(|text| serde_json::from_slice(&text).ok());
        let settings: Settings = read.unwrap_or_default();
        self.keep(settings.clone());
        settings
    }

    /// What the next `write` writes.
    pub fn keep(&self, settings: Settings) {
        *self.newest.lock().unwrap_or_else(PoisonError::into_inner) = settings;
    }

    /// Takes as long as the disk does. If it fails, the settings are simply not remembered.
    pub fn write(&self) {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        // The window changes this and must not wait for the disk.
        let newest = self.newest.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(self.path.parent().unwrap_or(&self.path))?;
            // Under another name first, so that a crash never leaves half a file.
            let new = self.path.with_extension("json.new");
            std::fs::write(&new, serde_json::to_vec_pretty(&newest)?)?;
            std::fs::rename(&new, &self.path)
        };
        let _ = write();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Folder;

    #[test]
    fn settings_come_back() {
        let folder = Folder::new("settings");
        let path = folder.path("Hinagata/settings.json");
        let settings = Settings { language: Language::German, appearance: Appearance::Dark, motion: Motion::Off };
        let store = Store::at(path.clone());
        store.keep(settings.clone());
        store.write();
        assert_eq!(Store::at(path).load(), settings);
        assert_eq!(std::fs::read_dir(folder.path("Hinagata")).unwrap().count(), 1, "nothing else is left there");
    }

    #[test]
    fn broken_or_incomplete_files_mean_defaults() {
        let folder = Folder::new("broken-settings");
        assert_eq!(Store::at(folder.write("settings.json", "{ this is not json")).load(), Settings::default());
        let older = Store::at(folder.write("settings.json", r#"{"appearance":"dark","unknown":1}"#)).load();
        assert_eq!(older, Settings { appearance: Appearance::Dark, ..Settings::default() });
    }
}
