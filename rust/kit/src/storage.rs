//! Best scores and other small numbers, kept in a text file in your home folder.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
enum Place {
    File,
    LearningFile,
    Memory,
}

static PLACE: Mutex<Place> = Mutex::new(Place::File);
thread_local! {
    // Each test runs on its own thread, so tests side by side don't see each other's scores.
    static MEMORY: RefCell<BTreeMap<String, i64>> = const { RefCell::new(BTreeMap::new()) };
}

/// Learning mode keeps its own scores, so they don't mix with the real game's.
pub fn use_learning_file() {
    *PLACE.lock().unwrap() = Place::LearningFile;
}

/// Keeps everything in memory, for tests: nothing is written to disk. Each
/// thread has its own scores, starting empty.
pub fn use_memory() {
    *PLACE.lock().unwrap() = Place::Memory;
}

fn path() -> Option<PathBuf> {
    let name = match *PLACE.lock().unwrap() {
        Place::File => "rust.txt",
        Place::LearningFile => "rust-learn.txt",
        Place::Memory => return None,
    };
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".classic-games").join(name))
}

fn read_all() -> BTreeMap<String, i64> {
    let Some(path) = path() else { return MEMORY.with_borrow(|memory| memory.clone()) };
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            Some((key.trim().to_owned(), value.trim().parse().ok()?))
        })
        .collect()
}

pub fn get(key: &str) -> Option<i64> {
    read_all().get(key).copied()
}

pub fn set(key: &str, value: i64) {
    let mut all = read_all();
    all.insert(key.to_owned(), value);
    let Some(path) = path() else {
        MEMORY.set(all);
        return;
    };
    let text: String = all.iter().map(|(key, value)| format!("{key} = {value}\n")).collect();
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(path, text);
}
