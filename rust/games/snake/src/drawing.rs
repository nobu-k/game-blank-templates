//! Snakes as text, for tests and for the learner's checks.

use std::collections::HashMap;

use crate::model::{COLS, Cell, ROWS};

/// One cell per line, head first, because the order matters.
pub fn describe_snake(snake: &[Cell]) -> String {
    if snake.is_empty() {
        return "an empty Vec".to_owned();
    }
    let count = format!("{} {}", snake.len(), if snake.len() == 1 { "cell" } else { "cells" });
    let mut lines: Vec<String> = snake.iter().map(|cell| format!("{cell:?}")).collect();
    lines.push(format!("({count}, head first)"));
    lines.join("\n")
}

/// Draws the part of the board around the snake, with numbered columns and
/// rows. H is the head, o the body, * the food, and X a head on its own body.
/// Only for cells on the board.
pub fn draw(snake: &[Cell], food: Option<Cell>) -> String {
    let mut marks: HashMap<Cell, char> = HashMap::new();
    for part in snake.iter().skip(1) {
        marks.insert(*part, 'o');
    }
    if let Some(food) = food {
        marks.insert(food, '*');
    }
    let head = snake[0];
    let mark = if marks.get(&head) == Some(&'o') { 'X' } else { 'H' };
    marks.insert(head, mark);

    let cells: Vec<Cell> = snake.iter().copied().chain(food).collect();
    let low_col = (cells.iter().map(|cell| cell.col).min().unwrap_or(0) - 1).max(0);
    let high_col = (cells.iter().map(|cell| cell.col).max().unwrap_or(0) + 1).min(COLS - 1);
    let low_row = (cells.iter().map(|cell| cell.row).min().unwrap_or(0) - 1).max(0);
    let high_row = (cells.iter().map(|cell| cell.row).max().unwrap_or(0) + 1).min(ROWS - 1);

    let mut lines = vec![format!("col   {}", (low_col..=high_col).map(|col| format!("{col:>3}")).collect::<String>())];
    for row in low_row..=high_row {
        let marks: String = (low_col..=high_col)
            .map(|col| format!("{:>3}", marks.get(&Cell { col, row }).copied().unwrap_or('.')))
            .collect();
        lines.push(format!("row{row:>3}{marks}"));
    }
    lines.join("\n")
}
