use std::path::PathBuf;

/// A path that isn't whole has to be ignored, says the specification of the XDG folders.
pub fn settings_folder() -> PathBuf {
    let set = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|path| path.is_absolute());
    set.unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join(".config")).join("hinagata")
}

pub fn language() -> String {
    language_from(|name| std::env::var(name).ok())
}

/// The first one that is set counts. `LANGUAGE` is a list, best first.
fn language_from(get: impl Fn(&str) -> Option<String>) -> String {
    let set = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(|name| get(name).filter(|value| !value.is_empty()));
    set.unwrap_or_default().split(':').next().unwrap_or_default().to_owned()
}

/// ponytail: desktops on Linux keep this in different places. Ask the settings portal once somebody needs it.
pub fn text_scale() -> f32 {
    1.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_language_that_is_set_counts() {
        let of = |set: &[(&str, &str)]| language_from(|name| set.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).into()));
        assert_eq!(of(&[("LANG", "ja_JP.UTF-8"), ("LANGUAGE", "fr:en")]), "fr");
        assert_eq!(of(&[("LANG", "es_ES"), ("LANGUAGE", ""), ("LC_ALL", "")]), "es_ES");
        assert_eq!(of(&[]), "");
    }
}
