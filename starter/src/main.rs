#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // An update can ask this before it takes the place of an older version.
    if std::env::args().nth(1).is_some_and(|argument| argument == "--version") {
        println!("Hinagata {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    hinagata::window::run();
}
