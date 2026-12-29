use super::{Texts, counted};

const MARK: char = ',';

pub const TEXTS: Texts = Texts {
    files: "Files",
    parts: "Parts",
    settings: "Settings",

    drop_files: "Drop files here",
    drop_hint: "Any files. Their lines are counted, and nothing in them changes.",
    choose_files: "Choose files",
    remove_all: "Remove all",
    remove: |name| format!("Remove {name}"),
    removed: |count| format!("{} removed from the list", counted(count, "file", "files", MARK)),
    undo: "Undo",
    undo_key: "Ctrl+Z",
    file_count: |count| counted(count, "file", "files", MARK),
    line_count: |count| counted(count, "line", "lines", MARK),
    start: "Count lines",

    counting: "Counting lines",
    cancel: "Cancel",
    cancelling: "Stopping",
    done: |count| format!("Done, {} in all", counted(count, "line", "lines", MARK)),
    cancelled: "Cancelled",
    close: "Close",
    quit_title: "Stop and quit?",
    quit_text: "Hinagata is still counting. If you quit now, the result is lost.",
    quit_keep: "Keep counting",
    quit_confirm: "Stop and quit",

    language: "Language",
    appearance: "Appearance",
    appearances: ["Like the system", "Light", "Dark"],
    motion: "Motion",
    motions: ["Like the system", "On", "Off"],

    not_found: "The file isn't there any more.",
    access_denied: "The system doesn't allow access.",
    system_error: |message| format!("The system reports: {message}"),
};
