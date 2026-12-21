//! Step 10: let the computer aim at random
//!
//! Right now the computer fires at the first square that isn't in shots, row
//! by row from the top left, starting with A1. Easy to see coming!
//!
//! Make it pick a random square instead, out of all the squares that aren't
//! in shots. If every square is in shots, return None.
//!
//! One way: loop over the grid as the code below does, but push every free
//! square onto a Vec instead of returning the first one. Then return a random
//! square from that Vec. random is a number from 0 up to, but not including,
//! 1: the checks hand you the ones they want.
//!
//! On Hard, the computer only aims at every other square, like the dark
//! squares of a chessboard: even the shortest ship covers one of those. It
//! does that by adding the other squares to shots before it asks this
//! function.

use seabattle::model::{Cell, SIZE};

use crate::step05_has_cell::has_cell;

pub fn computer_shot(shots: &[Cell], random: f64) -> Option<Cell> {
    // TODO: replace all of this.
    for row in 0..SIZE {
        for col in 0..SIZE {
            if !has_cell(shots, Cell { col, row }) {
                return Some(Cell { col, row });
            }
        }
    }
    None
}
