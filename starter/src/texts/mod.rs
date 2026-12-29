//! Every text that the user sees, in every language. A language that lacks one doesn't compile.

mod de;
mod en;

use crate::core::error::Error;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    English,
    German,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::German];

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::English => &en::TEXTS,
            Self::German => &de::TEXTS,
        }
    }

    /// The name of the language in itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::German => "Deutsch",
        }
    }

    /// From a tag like `de-AT`. English for all others.
    pub fn from_tag(tag: &str) -> Self {
        match tag.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase().as_str() {
            "de" => Self::German,
            _ => Self::English,
        }
    }

    /// For the texts that GPUI Kit brings along.
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::German => "de",
        }
    }
}

/// A text with a name in it.
pub type With = fn(&str) -> String;
/// A text that is another one for 1.
pub type Count = fn(u64) -> String;

pub struct Texts {
    // The sidebar.
    pub files: &'static str,
    pub parts: &'static str,
    pub settings: &'static str,

    // Files.
    pub drop_files: &'static str,
    pub drop_hint: &'static str,
    pub choose_files: &'static str,
    pub remove_all: &'static str,
    pub remove: With,
    pub removed: Count,
    pub undo: &'static str,
    /// As it is written on the keys.
    pub undo_key: &'static str,
    pub file_count: Count,
    pub line_count: Count,
    pub start: &'static str,

    // A job.
    pub counting: &'static str,
    pub cancel: &'static str,
    pub cancelling: &'static str,
    pub done: Count,
    pub cancelled: &'static str,
    pub close: &'static str,
    pub quit_title: &'static str,
    pub quit_text: &'static str,
    pub quit_keep: &'static str,
    pub quit_confirm: &'static str,

    // Settings. Each choice is in the order of its enum.
    pub language: &'static str,
    pub appearance: &'static str,
    pub appearances: [&'static str; 3],
    pub motion: &'static str,
    pub motions: [&'static str; 3],

    // What went wrong.
    pub not_found: &'static str,
    pub access_denied: &'static str,
    pub system_error: With,
}

impl Texts {
    pub fn error(&self, error: &Error) -> String {
        match error {
            Error::NotFound => self.not_found.into(),
            Error::AccessDenied => self.access_denied.into(),
            Error::Cancelled => self.cancelled.into(),
            Error::System(message) => (self.system_error)(message),
        }
    }
}

/// 1234567 as "1,234,567" or "1.234.567".
fn grouped(number: u64, mark: char) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(mark);
        }
        grouped.push(digit);
    }
    grouped
}

/// "1 line" or "2 lines".
fn counted(count: u64, one: &str, many: &str, mark: char) -> String {
    format!("{}\u{A0}{}", grouped(count, mark), if count == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_look_as_the_language_writes_them() {
        assert_eq!([0, 999, 1000, 1234567].map(|number| grouped(number, ',')), ["0", "999", "1,000", "1,234,567"]);
        assert_eq!((Language::German.texts().line_count)(1), "1\u{A0}Zeile");
        assert_eq!((Language::English.texts().line_count)(12000), "12,000\u{A0}lines");
    }

    #[test]
    fn the_language_comes_from_the_tag_of_the_system() {
        for (tag, language) in
            [("de-AT", Language::German), ("de_DE.UTF-8", Language::German), ("ja", Language::English), ("", Language::English)]
        {
            assert_eq!(Language::from_tag(tag), language, "{tag}");
        }
    }
}
