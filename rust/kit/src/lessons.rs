//! Short lessons on the parts of Rust the steps use, each with a quiz. They
//! are optional: the guide offers the ones that help with the step at hand,
//! and the game list has a button for all of them. Rust can't run code from a
//! string, so every piece of code in a lesson comes with a function that runs
//! the same code: tests check that the two match, and that every right answer
//! is what the code really gives.

use std::sync::OnceLock;

use crate::checks;

/// The answer for code that panics.
pub const PANICS: &str = "it panics";

/// A piece of code, made with the code! macro.
pub struct Code {
    /// The code as the window shows it. Its last line is the value it gives.
    pub text: &'static str,
    /// The same code as Rust sees it, from stringify!, for the test that
    /// checks text is the same code.
    pub tokens: &'static str,
    /// Runs the code and writes what it gives with {:?}.
    pub run: fn() -> String,
}

/// What a piece of code gives, written with {:?}, or PANICS.
pub fn outcome(code: &Code) -> String {
    checks::catch_quietly(code.run).unwrap_or_else(|_| PANICS.to_owned())
}

pub enum Question {
    /// Shows code and asks what it gives. The choices are written with {:?},
    /// or PANICS. The right one comes first; the window mixes them up.
    Code { code: Code, choices: &'static [&'static str], why: &'static str },
    /// Shows a value and asks which piece of code gives it. The right one comes first.
    Pick { target: &'static str, choices: Vec<Code>, why: &'static str },
}

pub struct Lesson {
    pub id: &'static str,
    /// A short name, for the button that opens the lesson.
    pub label: &'static str,
    pub title: &'static str,
    /// The heading it comes under in the list of all lessons.
    pub group: &'static str,
    /// Lessons that help to know first.
    pub before: &'static [&'static str],
    /// Paragraphs. Text in `backticks` shows as code.
    pub explain: &'static [&'static str],
    /// Code to show with what it gives.
    pub example: Code,
    pub questions: Vec<Question>,
    /// Finds what the lesson is about in the body of a finished function,
    /// in its signature, or in the hint of a step: see has.
    pub code: &'static [&'static str],
    pub signature: &'static [&'static str],
    pub hint: &'static [&'static str],
}

/// A Cell as the games have it, for the quizzes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// Code to show, and a function that runs the same code. The statements go in
/// braces, then comes the value to write, which may borrow what they made:
/// code!("let v = vec![1, 2];\n&v[1..]" => { let v = vec![1, 2]; } &v[1..])
macro_rules! code {
    ($text:literal => { $($statements:tt)* } $($value:tt)+) => {
        $crate::lessons::Code {
            text: $text,
            tokens: stringify!($($statements)* $($value)+),
            run: || {
                $($statements)*
                format!("{:?}", $($value)+)
            },
        }
    };
    ($text:literal => $($value:tt)+) => {
        $crate::lessons::Code { text: $text, tokens: stringify!($($value)+), run: || format!("{:?}", $($value)+) }
    };
}

mod list;

/// Every lesson, in the order of the list.
pub fn all() -> &'static [Lesson] {
    static ALL: OnceLock<Vec<Lesson>> = OnceLock::new();
    ALL.get_or_init(list::lessons)
}

pub fn find(id: &str) -> Option<&'static Lesson> {
    all().iter().find(|lesson| lesson.id == id)
}

/// The numbers 0 to count - 1 in a mixed-up order, always the same for a seed.
pub fn mixed_up(count: usize, seed: &str) -> Vec<usize> {
    let mut hash: u32 = 7;
    for byte in seed.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    let mut order: Vec<usize> = (0..count).collect();
    for i in (1..count).rev() {
        hash = hash.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        order.swap(i, (hash >> 8) as usize % (i + 1));
    }
    order
}

/// A function from a game.rs: from `pub fn` to the brace that opens the body,
/// and the body, with any helper functions after it.
#[derive(Debug, PartialEq)]
pub struct FunctionSource {
    pub signature: String,
    pub body: String,
}

/// The function called name in the text of a game.rs, without comments. It
/// ends where the next pub fn starts.
pub fn function_source(source: &str, name: &str) -> Option<FunctionSource> {
    let lines: Vec<&str> = source.lines().collect();
    let starts = |line: &&str| line.starts_with(&format!("pub fn {name}(")) || line.starts_with(&format!("pub fn {name}<"));
    let start = lines.iter().position(starts)?;
    let end = lines[start + 1..].iter().position(|line| line.starts_with("pub fn ")).map_or(lines.len(), |next| start + 1 + next);
    let text = lines[start..end].iter().filter(|line| !line.trim_start().starts_with("//")).copied().collect::<Vec<_>>().join("\n");
    let (signature, body) = text.split_at(text.find("{\n").unwrap_or(text.len()));
    Some(FunctionSource { signature: signature.to_owned(), body: body.to_owned() })
}

/// Whether text has pattern in it. In a pattern, # stands for one or more
/// letters, digits or _: "#[" finds indexing such as board[row].
pub fn has(text: &str, pattern: &str) -> bool {
    fn matches_at(text: &[u8], pattern: &[u8], at: usize) -> bool {
        match pattern.split_first() {
            None => true,
            Some((b'#', rest)) => {
                let mut end = at;
                while end < text.len() && (text[end].is_ascii_alphanumeric() || text[end] == b'_') {
                    end += 1;
                    if matches_at(text, rest, end) {
                        return true;
                    }
                }
                false
            }
            Some((first, rest)) => text.get(at) == Some(first) && matches_at(text, rest, at + 1),
        }
    }
    (0..text.len()).any(|at| matches_at(text.as_bytes(), pattern.as_bytes(), at))
}

fn has_any(text: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| has(text, pattern))
}

/// The lessons about what a function uses, or what its hint mentions.
pub fn lessons_for(source: Option<&FunctionSource>, hint: &str) -> Vec<&'static Lesson> {
    all()
        .iter()
        .filter(|lesson| {
            source.is_some_and(|source| has_any(&source.body, lesson.code) || has_any(&source.signature, lesson.signature))
                || has_any(hint, lesson.hint)
        })
        .collect()
}

/// The lessons that help with a step of a game: what the finished function in
/// games/<game>/src/game.rs uses, and what the step's hint mentions.
pub fn for_step(game: &str, name: &str, hint: &str) -> Vec<&'static Lesson> {
    let path = crate::learn::workspace().join("games").join(game).join("src").join("game.rs");
    let source = std::fs::read_to_string(path).ok();
    lessons_for(source.as_deref().and_then(|source| function_source(source, name)).as_ref(), hint)
}

/// Whether every question of a lesson has been answered right.
pub fn is_done(id: &str) -> bool {
    crate::storage::get_learning(&format!("lesson.{id}")) == Some(1)
}

/// Remembers that every question of a lesson was answered right.
pub fn mark_done(id: &str) {
    crate::storage::set_learning(&format!("lesson.{id}"), 1);
}
