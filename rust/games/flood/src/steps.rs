//! The steps of Flood, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{KEY, board_from, draw, draw_cells};
use crate::look::NAMES;
use crate::model::{Board, Cell};

const SAMPLE: &str = "
0 0 4
2 0 1
3 5 1";

const PAINTED: &str = "
0 0 1
2 0 1
2 2 1";

const WINDING: &str = "
0 0 1 2
1 0 0 2
1 1 0 2
2 0 0 0";

const AHEAD: &str = "
0 1 1 2
0 2 1 2
3 3 1 0
0 0 1 0";

fn cell(col: usize, row: usize) -> Cell {
    Cell { col, row }
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // checks describe what a function returned: a Vec
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort_by_key(|cell| (cell.row, cell.col));
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

/// Such as "2 (blue)".
fn describe_color(color: &u8) -> String {
    match NAMES.get(*color as usize) {
        Some(name) => format!("{color} ({name})"),
        None => color.to_string(),
    }
}

/// How many rows a board has, and how many squares in each.
#[allow(clippy::ptr_arg)]
fn describe_shape(board: &Board) -> String {
    let mut widths: Vec<usize> = Vec::new();
    for squares in board {
        if !widths.contains(&squares.len()) {
            widths.push(squares.len());
        }
    }
    let widths = if widths.is_empty() { "no".to_owned() } else { widths.iter().map(usize::to_string).collect::<Vec<_>>().join(" or ") };
    format!("{} rows of {widths} squares", board.len())
}

#[allow(clippy::ptr_arg)]
fn describe_board(board: &Board) -> String {
    draw(board)
}

/// Shows the board a check is about, and what its numbers mean.
fn on_board(check: Check, drawing: &str) -> Check {
    check.with_context("board (row 0 is the top row)", draw(&board_from(drawing))).with_context("colors", KEY)
}

/// A random that gives these numbers, one after the other, again and again.
fn numbers(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

fn color_at(rules: Rules) -> Vec<Check> {
    [(cell(0, 0), 0), (cell(2, 0), 4), (cell(0, 1), 2), (cell(1, 2), 5)]
        .into_iter()
        .map(|(at, expected)| {
            on_board(check(format!("color_at(&board, {at:?})"), move || (rules.color_at)(&board_from(SAMPLE), at), expected.to_string()), SAMPLE)
        })
        .collect()
}

fn neighbors_of(rules: Rules) -> Vec<Check> {
    [
        (cell(1, 2), 4, vec![cell(1, 1), cell(0, 2), cell(2, 2), cell(1, 3)]),
        (cell(0, 0), 4, vec![cell(1, 0), cell(0, 1)]),
        (cell(3, 2), 4, vec![cell(3, 1), cell(2, 2), cell(3, 3)]),
        (cell(3, 3), 4, vec![cell(3, 2), cell(2, 3)]),
        (cell(0, 0), 1, vec![]),
    ]
    .into_iter()
    .map(|(at, size, expected)| {
        Check::new(format!("neighbors_of({at:?}, {size})"), move || (rules.neighbors_of)(at, size), describe_cells(&expected), describe_cells)
    })
    .collect()
}

fn recolor(rules: Rules) -> Vec<Check> {
    [
        (vec![cell(0, 0), cell(1, 0), cell(1, 1)], 3, "3 3 1\n2 3 1\n2 2 1"),
        (vec![cell(2, 0), cell(2, 1), cell(2, 2)], 0, "0 0 0\n2 0 0\n2 2 0"),
        (vec![], 5, "0 0 1\n2 0 1\n2 2 1"),
    ]
    .into_iter()
    .map(|(cells, color, expected)| {
        let shown = describe_cells(&cells);
        on_board(
            Check::new(format!("recolor(board, &cells, {color})"), move || (rules.recolor)(board_from(PAINTED), &cells, color), expected, describe_board),
            PAINTED,
        )
        .with_context("cells", shown)
    })
    .collect()
}

fn region(rules: Rules) -> Vec<Check> {
    [
        (WINDING, "# # . .\n. # # .\n. . # .\n. # # #", 8),
        ("4 4 4\n4 4 4\n4 4 4", "# # #\n# # #\n# # #", 9),
        ("2 2 2\n2 0 2\n2 2 2", "# # #\n# . #\n# # #", 8),
        ("3 1\n1 3", "# .\n. .", 1),
    ]
    .into_iter()
    .map(|(drawing, expected, count)| {
        let size = board_from(drawing).len();
        on_board(
            Check::new(
                "region(&board)",
                move || (rules.region)(&board_from(drawing)),
                format!("{expected}\n({count} in the Vec)"),
                move |cells: &Vec<Cell>| format!("{}\n({} in the Vec)", draw_cells(size, cells), cells.len()),
            ),
            drawing,
        )
    })
    .collect()
}

fn is_one_color(rules: Rules) -> Vec<Check> {
    [("2 2\n2 2", true), ("2 2\n2 1", false), ("1 2 2\n2 2 2\n2 2 2", false), ("4", true)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("is_one_color(&board)", move || (rules.is_one_color)(&board_from(drawing)), expected.to_string()), drawing))
        .collect()
}

fn moves_left(rules: Rules) -> Vec<Check> {
    [(0, 25, 25), (7, 25, 18), (25, 25, 0), (5, 19, 14)]
        .into_iter()
        .map(|(moves, limit, left)| check(format!("moves_left({moves}, {limit})"), move || (rules.moves_left)(moves, limit), left.to_string()))
        .collect()
}

fn region_size_after(rules: Rules) -> Vec<Check> {
    [(1, 7), (3, 4), (0, 2)]
        .into_iter()
        .map(|(color, expected)| {
            on_board(
                check(format!("region_size_after(&board, {color})"), move || (rules.region_size_after)(&board_from(AHEAD), color), expected.to_string()),
                AHEAD,
            )
        })
        .collect()
}

fn best_color(rules: Rules) -> Vec<Check> {
    [(AHEAD, 1), ("0 1\n2 0", 1), ("3 0 0\n3 3 0\n2 2 0", 0), ("0 5\n5 5", 5)]
        .into_iter()
        .map(|(drawing, expected)| {
            on_board(Check::new("best_color(&board)", move || (rules.best_color)(&board_from(drawing)), describe_color(&expected), describe_color), drawing)
        })
        .collect()
}

fn random_board(rules: Rules) -> Vec<Check> {
    vec![
        Check::new("random_board(2, 6, &mut || 0.0)", move || (rules.random_board)(2, 6, &mut || 0.0), "0 0\n0 0", describe_board),
        Check::new("random_board(2, 3, &mut || 0.99)", move || (rules.random_board)(2, 3, &mut || 0.99), "2 2\n2 2", describe_board),
        Check::new(
            "random_board(3, 6, &mut random), where random() gives 0.0, 0.2, 0.4, 0.6, 0.8 and 0.99",
            move || (rules.random_board)(3, 6, &mut numbers(&[0.0, 0.2, 0.4, 0.6, 0.8, 0.99])),
            "0 1 2\n3 4 5\n0 1 2",
            describe_board,
        ),
        Check::new(
            "random_board(14, 6, &mut || random.next_f64())",
            move || {
                let mut random = kit::Random::new();
                (rules.random_board)(14, 6, &mut || random.next_f64())
            },
            "14 rows of 14 squares",
            describe_shape,
        ),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "color_at",
            file: "step01_color_at.rs",
            goal: "Find the color of a square.",
            hint: "board[row] is a row, and board[row][col] is a square in it. Mind the order: the row comes first. cell.row and cell.col are usize, so they can go between the brackets as they are.",
            try_it: "The board shows its colors, each with its own mark: diagonal stripes, the same in every game until step 9. Picking a color doesn't change the board yet.",
            checks: color_at,
        },
        Step {
            name: "neighbors_of",
            file: "step02_neighbors_of.rs",
            goal: "List the neighbors of a square that are on the board.",
            hint: "Make an empty Vec with let mut neighbors = Vec::new(); and push each neighbor that is on the board: if cell.col > 0 { neighbors.push(Cell { col: cell.col - 1, row: cell.row }); }, and the same for the other three. On the right, the test is cell.col + 1 < size.",
            try_it: "The white line around your region now takes in the squares next to the corner that have its color. Picking a color still doesn't change the board: that's next.",
            checks: neighbors_of,
        },
        Step {
            name: "recolor",
            file: "step03_recolor.rs",
            goal: "Paint a list of squares in one color.",
            hint: "The board is yours: write let mut board = board; first, then for cell in cells { board[cell.row][cell.col] = color; }, and return board.",
            try_it: "Pick a color with the buttons, the keys 1 to 6, or by clicking a square: the squares inside the white line take it. But the region never gets past the squares next to the corner. You'll fix that next.",
            checks: recolor,
        },
        Step {
            name: "region",
            file: "step04_region.rs",
            goal: "Find every square connected to the top-left corner by its color.",
            hint: "Cells can be compared with ==, so cells.contains(&cell) tells you whether the Vec has it. In visit, neighbors_of(cell, board.len()) gives you the neighbors, and for neighbor in ... { visit(board, neighbor, color, cells); } visits them all. cells is already a &mut Vec there, so pass it on as it is.",
            try_it: "Pick colors one after the other: your region floods across the board, stripe by stripe. This is Flood!",
            checks: region,
        },
        Step {
            name: "is_one_color",
            file: "step05_is_one_color.rs",
            goal: "Find out whether the whole board has one color.",
            hint: "Two for loops, one inside the other, go through every square: for squares in board, then for &color in squares. As soon as one has another color than the corner, return false; after the loops, return true. Or count your region: a board has board.len() * board.len() squares.",
            try_it: "Fill the whole board: you win, and Best keeps your fewest moves for each size. The small board is quickest.",
            checks: is_one_color,
        },
        Step {
            name: "moves_left",
            file: "step06_moves_left.rs",
            goal: "Work out how many moves are left.",
            hint: "Subtract the moves you made from the limit.",
            try_it: "The Left number counts down. Pick two colors again and again, and run out on purpose: then Try again starts the same board over.",
            checks: moves_left,
        },
        Step {
            name: "region_size_after",
            file: "step07_region_size_after.rs",
            goal: "Count the squares your region would have after picking a color.",
            hint: "recolor(board.clone(), &region(board), color) is the board after the move. Find the region on that board, and return its len().",
            try_it: "Point at a color button or at a square: the line under the board says how big your region would grow.",
            checks: region_size_after,
        },
        Step {
            name: "best_color",
            file: "step08_best_color.rs",
            goal: "Find the color that grows your region the most.",
            hint: "for color in 1..COLORS goes through the other colors. Use > rather than >= to compare, so that on a tie the lower color stays.",
            try_it: "Press Hint: it marks the color that grows your region the most. Follow the hints for a whole game: do they get you there within the moves?",
            checks: best_color,
        },
        Step {
            name: "random_board",
            file: "step09_random_board.rs",
            goal: "Make a board of random colors.",
            hint: "(random() * colors as f64) as u8 is a random color: as u8 drops everything after the decimal point. Two for loops, one inside the other, can push colors onto a row and rows onto the board.",
            try_it: "Press New game: every board is different now. Can you flood one within the moves? Try the other sizes too.",
            checks: random_board,
        },
    ]
}
