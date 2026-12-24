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
/// In tests that asked for memory, everything stays in memory.
pub fn use_learning_file() {
    let mut place = PLACE.lock().unwrap();
    if *place != Place::Memory {
        *place = Place::LearningFile;
    }
}

/// Keeps everything in memory, for tests: nothing is written to disk. Each
/// thread has its own scores, starting empty.
pub fn use_memory() {
    *PLACE.lock().unwrap() = Place::Memory;
}

fn place() -> Place {
    *PLACE.lock().unwrap()
}

/// Learning mode's file, or memory in tests.
fn learning_place() -> Place {
    if place() == Place::Memory { Place::Memory } else { Place::LearningFile }
}

fn path(place: Place) -> Option<PathBuf> {
    let name = match place {
        Place::File => "rust.txt",
        Place::LearningFile => "rust-learn.txt",
        Place::Memory => return None,
    };
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".classic-games").join(name))
}

fn read_all(place: Place) -> BTreeMap<String, i64> {
    let Some(path) = path(place) else { return MEMORY.with_borrow(|memory| memory.clone()) };
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            Some((key.trim().to_owned(), value.trim().parse().ok()?))
        })
        .collect()
}

fn write(place: Place, key: &str, value: i64) {
    let mut all = read_all(place);
    all.insert(key.to_owned(), value);
    let Some(path) = path(place) else {
        MEMORY.set(all);
        return;
    };
    let text: String = all.iter().map(|(key, value)| format!("{key} = {value}\n")).collect();
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(path, text);
}

pub fn get(key: &str) -> Option<i64> {
    read_all(place()).get(key).copied()
}

pub fn set(key: &str, value: i64) {
    write(place(), key, value);
}

/// Like get, but always from learning mode's file (or memory in tests). The
/// quizzes keep their progress there, also when they're opened from the game list.
pub fn get_learning(key: &str) -> Option<i64> {
    read_all(learning_place()).get(key).copied()
}

/// Like set, but always in learning mode's file (or memory in tests).
pub fn set_learning(key: &str, value: i64) {
    write(learning_place(), key, value);
}
