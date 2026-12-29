//! What can go wrong. `texts` has a sentence for each, in every language.

use std::io::ErrorKind;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    NotFound,
    AccessDenied,
    /// The user stopped it, which is no trouble.
    Cancelled,
    /// In the words of the system.
    System(String),
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::PermissionDenied => Self::AccessDenied,
            _ => Self::System(error.to_string()),
        }
    }
}
