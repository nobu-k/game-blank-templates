//! Works out a puzzle from its clues alone, one line at a time, the way people
//! do: a square that is filled in every way a line's clue fits is filled for
//! sure, and one that is empty in every way is empty for sure. The game uses it
//! to pick Random puzzles that have one answer and need no guessing. It's not
//! one of the steps, so it doesn't use them.

use crate::model::{Clue, Clues, Grid, Mark};

/// What is known about a square: filled (Some(true)), empty (Some(false)) or not yet (None).
type Known = Option<bool>;

/// Whether a clue's runs are all above 0 and fit in length.
fn fits(clue: &[usize], length: usize) -> bool {
    clue.iter().all(|run| *run > 0) && clue.iter().sum::<usize>() + clue.len() <= length + 1
}

/// Every way of placing a clue's runs on a line, given what is known.
struct Placer<'a> {
    clue: &'a [usize],
    known: &'a [Known],
    /// The room the runs from each index on need, with a gap before each.
    room: Vec<usize>,
    line: Vec<bool>,
    can_fill: Vec<bool>,
    can_empty: Vec<bool>,
    ways: usize,
}

impl Placer<'_> {
    fn place(&mut self, index: usize, start: usize) {
        let length = self.known.len();
        if index == self.clue.len() {
            if self.known[start.min(length)..].contains(&Some(true)) {
                return;
            }
            self.ways += 1;
            for (at, is_filled) in self.line.iter().enumerate() {
                if *is_filled {
                    self.can_fill[at] = true;
                } else {
                    self.can_empty[at] = true;
                }
            }
            return;
        }
        let run = self.clue[index];
        let mut at = start;
        while at + run + self.room[index + 1] <= length {
            // Squares skipped over stay empty, so none of them may be filled.
            if at > start && self.known[at - 1] == Some(true) {
                break;
            }
            // The run can't cover a square known to be empty, or end right before a filled one.
            let blocked = self.known[at..at + run].contains(&Some(false));
            let touches = at + run < length && self.known[at + run] == Some(true);
            if !blocked && !touches {
                self.line[at..at + run].fill(true);
                self.place(index + 1, at + run + 1);
                self.line[at..at + run].fill(false);
            }
            at += 1;
        }
    }
}

/// What is known about a line once its clue is taken into account, or None
/// if the clue can't be placed on it at all.
fn settle(clue: &[usize], known: &[Known]) -> Option<Vec<Known>> {
    let length = known.len();
    if !fits(clue, length) {
        return None;
    }
    let room = (0..=clue.len()).map(|index| clue[index..].iter().map(|run| run + 1).sum()).collect();
    let mut placer =
        Placer { clue, known, room, line: vec![false; length], can_fill: vec![false; length], can_empty: vec![false; length], ways: 0 };
    placer.place(0, 0);
    if placer.ways == 0 {
        return None;
    }
    let settled = known
        .iter()
        .enumerate()
        .map(|(at, each)| match each {
            Some(_) => *each,
            None if placer.can_fill[at] == placer.can_empty[at] => None,
            None => Some(placer.can_fill[at]),
        })
        .collect();
    Some(settled)
}

/// The clue of a line, or an empty one if there is none.
fn clue_at(clues: &[Clue], index: usize) -> &[usize] {
    clues.get(index).map_or(&[], Vec::as_slice)
}

/// The only grid that fits the clues, if line logic alone can find it. None
/// if it can't, because the puzzle needs guessing, has several answers or none.
pub fn solve_by_lines(clues: &Clues, size: usize) -> Option<Grid> {
    let mut known: Vec<Vec<Known>> = vec![vec![None; size]; size];
    let mut is_changing = true;
    while is_changing {
        is_changing = false;
        for index in 0..size {
            let row = settle(clue_at(&clues.rows, index), &known[index])?;
            let line: Vec<Known> = known.iter().map(|squares| squares[index]).collect();
            let column = settle(clue_at(&clues.columns, index), &line)?;
            for other in 0..size {
                if known[index][other] != row[other] {
                    known[index][other] = row[other];
                    is_changing = true;
                }
                if known[other][index].is_none() && column[other].is_some() {
                    known[other][index] = column[other];
                    is_changing = true;
                }
            }
        }
    }
    known
        .iter()
        .map(|squares| squares.iter().map(|square| square.map(|is_filled| if is_filled { Mark::Filled } else { Mark::Empty })).collect())
        .collect()
}
