use super::{Texts, counted};

const MARK: char = '.';

pub const TEXTS: Texts = Texts {
    files: "Dateien",
    parts: "Bausteine",
    settings: "Einstellungen",

    drop_files: "Dateien hierher ziehen",
    drop_hint: "Beliebige Dateien. Ihre Zeilen werden gezählt, geändert wird darin nichts.",
    choose_files: "Dateien auswählen",
    remove_all: "Alle entfernen",
    remove: |name| format!("{name} entfernen"),
    removed: |count| format!("{} aus der Liste entfernt", counted(count, "Datei", "Dateien", MARK)),
    undo: "Rückgängig",
    undo_key: "Strg+Z",
    file_count: |count| counted(count, "Datei", "Dateien", MARK),
    line_count: |count| counted(count, "Zeile", "Zeilen", MARK),
    start: "Zeilen zählen",

    counting: "Zeilen werden gezählt",
    cancel: "Abbrechen",
    cancelling: "Wird gestoppt",
    done: |count| format!("Fertig, zusammen {}", counted(count, "Zeile", "Zeilen", MARK)),
    cancelled: "Abgebrochen",
    close: "Schließen",
    quit_title: "Abbrechen und beenden?",
    quit_text: "Hinagata zählt noch. Wenn du es jetzt beendest, geht das Ergebnis verloren.",
    quit_keep: "Weiterzählen",
    quit_confirm: "Abbrechen und beenden",

    language: "Sprache",
    appearance: "Darstellung",
    appearances: ["Wie das System", "Hell", "Dunkel"],
    motion: "Bewegung",
    motions: ["Wie das System", "An", "Aus"],

    not_found: "Die Datei ist nicht mehr da.",
    access_denied: "Das System erlaubt den Zugriff nicht.",
    system_error: |message| format!("Das System meldet: {message}"),
};
