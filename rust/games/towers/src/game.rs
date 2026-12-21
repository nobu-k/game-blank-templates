//! The functions learners write, in step order. These are the solutions.

use crate::model::{Move, Pegs};

/// Step 1: the pegs at the start of a game with size discs: all of them on
/// the left peg, the largest at the bottom.
pub fn start_pegs(size: u32) -> Pegs {
    let mut tower = Vec::new();
    for disc in (1..=size).rev() {
        tower.push(disc);
    }
    vec![tower, vec![], vec![]]
}

/// Step 2: the disc on top of a peg, or 0 when the peg is empty.
pub fn top_disc(peg: &[u32]) -> u32 {
    match peg.last() {
        Some(disc) => *disc,
        None => 0,
    }
}

/// Step 3: the pegs after the top disc of peg from moves onto peg to.
pub fn move_disc(pegs: Pegs, from: usize, to: usize) -> Pegs {
    let mut pegs = pegs;
    if let Some(disc) = pegs[from].pop() {
        pegs[to].push(disc);
    }
    pegs
}

/// Step 4: whether the top disc of peg from may go on peg to: onto an empty
/// peg, or onto a larger disc.
pub fn can_move(pegs: &Pegs, from: usize, to: usize) -> bool {
    let disc = top_disc(&pegs[from]);
    let below = top_disc(&pegs[to]);
    if disc == 0 {
        return false;
    }
    if below == 0 {
        return true;
    }
    disc < below
}

/// Step 5: whether all size discs are on the right peg.
pub fn is_solved(pegs: &Pegs, size: u32) -> bool {
    pegs[2].len() == size as usize
}

/// Step 6: the fewest moves that take a tower of size discs across.
pub fn fewest_moves(size: u32) -> u32 {
    2u32.pow(size) - 1
}

/// Step 7: the peg that is neither from nor to.
pub fn spare_of(from: usize, to: usize) -> usize {
    3 - from - to
}

/// Step 8: the moves that take a tower of size discs from peg from to peg
/// to: the smaller discs out of the way onto the spare peg, the largest
/// across, and the smaller ones on top of it.
pub fn solve(size: u32, from: usize, to: usize) -> Vec<Move> {
    if size == 0 {
        return Vec::new();
    }
    let spare = spare_of(from, to);
    let mut moves = solve(size - 1, from, spare);
    moves.push(Move { from, to });
    moves.extend(solve(size - 1, spare, to));
    moves
}

/// Step 9: the rating of a finished game, from its moves and the fewest it could take.
pub fn rating(moves: u32, size: u32) -> &'static str {
    let fewest = fewest_moves(size);
    if moves <= fewest {
        return "Perfect!";
    }
    if moves * 2 <= fewest * 3 {
        return "Very good";
    }
    if moves <= fewest * 2 {
        return "Good";
    }
    "Solved"
}
