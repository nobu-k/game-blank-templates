//! The steps of Reversi, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Cell, Direction, Player};

const EMPTY: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

const START: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . P Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// The start, with a yellow disc on Cell { col: 2, row: 3 }.
const START_PLUS_ONE: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y P Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// The start, after yellow played on Cell { col: 2, row: 3 }.
const START_FLIPPED: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y Y Y . . .
. . . Y P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// Yellow on Cell { col: 2, row: 3 } has a line to check in every direction.
const LINES: &str = "
. . P . . . . .
Y . P . . . . .
. P P . . . . .
. Y . P P P Y .
. P . P . . . .
. . . . Y . . .
. . . . . . . .
. . . . . . . .
";

/// Yellow has no move here, purple has three.
const BLOCKED: &str = "
Y Y Y . . . . .
Y P Y . . . . .
Y Y Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

const ALL_YELLOW: &str = "
Y Y Y . . . . .
Y Y Y . . . . .
Y Y Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// Yellow could play on Cell { col: 4, row: 3 }, if it were empty.
const ONE_ROW: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . Y P P . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// Yellow's first move flips one disc, its second one three.
const GREEDY: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. Y P . . . . .
. . . . . . . .
. . . . . . . .
. P P P Y . . .
. . . . . . . .
";

const FULL: &str = "
Y Y Y Y Y Y Y Y
Y Y Y Y Y Y Y Y
Y Y Y P P Y Y Y
Y Y P P P P Y Y
Y P P P P P P Y
P P P P P P P P
P P P P Y Y P P
P P P P Y Y Y P
";

/// Shows the board a check is about.
fn on_board(check: Check, drawing: &str) -> Check {
    check.with_context("board", draw(&board_from(drawing), &[]))
}

/// Shows the board a check is about, with + on the cell it's about.
fn on_cell(check: Check, drawing: &str, cell: Cell) -> Check {
    check.with_context("board (+ is the cell)", draw(&board_from(drawing), &[('+', &[cell])]))
}

/// Cells drawn as * on the board, with + on the cell, if any, and how many the list has.
fn describe_cells_on(drawing: &'static str, cell: Option<Cell>) -> impl Fn(&Vec<Cell>) -> String + 'static {
    move |cells: &Vec<Cell>| {
        let plus: Vec<Cell> = cell.into_iter().collect();
        let picture = draw(&board_from(drawing), &[('*', cells), ('+', &plus)]);
        let noun = if cells.len() == 1 { "cell" } else { "cells" };
        format!("{picture}\n({} {noun} in the list)", cells.len())
    }
}

fn cell_text(cell: Cell) -> String {
    format!("Cell {{ col: {}, row: {} }}", cell.col, cell.row)
}

fn direction_text(direction: Direction) -> String {
    format!("Direction {{ col: {}, row: {} }}", direction.col, direction.row)
}

fn cells(pairs: &[(i32, i32)]) -> Vec<Cell> {
    pairs.iter().map(|&(col, row)| Cell { col, row }).collect()
}

fn piece_at(rules: Rules) -> Vec<Check> {
    let find = move |col: i32, row: i32, expected: Option<Player>| {
        let cell = Cell { col, row };
        on_board(check(format!("piece_at(&board, {})", cell_text(cell)), move || (rules.piece_at)(&board_from(LINES), cell), format!("{expected:?}")), LINES)
    };
    vec![
        find(2, 0, Some(Player::Purple)),
        find(0, 1, Some(Player::Yellow)),
        find(0, 0, None),
        find(8, 3, None),
        find(2, -1, None),
    ]
}

fn next_cell(rules: Rules) -> Vec<Check> {
    let step = move |cell: Cell, direction: Direction, expected: Cell| {
        check(format!("next_cell({}, {})", cell_text(cell), direction_text(direction)), move || (rules.next_cell)(cell, direction), format!("{expected:?}"))
    };
    vec![
        step(Cell { col: 3, row: 4 }, Direction { col: 1, row: 0 }, Cell { col: 4, row: 4 }),
        step(Cell { col: 3, row: 4 }, Direction { col: -1, row: 1 }, Cell { col: 2, row: 5 }),
        step(Cell { col: 0, row: 7 }, Direction { col: 0, row: 1 }, Cell { col: 0, row: 8 }),
    ]
}

fn place_discs(rules: Rules) -> Vec<Check> {
    let shown = |board: &Board| draw(board, &[]);
    let place = move |call: &str, placed: &'static [(i32, i32)], player: Player, expected: &str| {
        let expected = draw(&board_from(expected), &[]);
        on_board(Check::new(call, move || (rules.place_discs)(board_from(START), &cells(placed), player), expected, shown), START)
    };
    vec![
        place("place_discs(board, &[Cell { col: 2, row: 3 }], Player::Yellow)", &[(2, 3)], Player::Yellow, START_PLUS_ONE),
        place(
            "place_discs(board, &[Cell { col: 2, row: 3 }, Cell { col: 3, row: 3 }], Player::Yellow)",
            &[(2, 3), (3, 3)],
            Player::Yellow,
            START_FLIPPED,
        ),
        place("place_discs(board, &[], Player::Purple)", &[], Player::Purple, START),
    ]
}

fn flips_in_direction(rules: Rules) -> Vec<Check> {
    let look = move |cell: Cell, direction: Direction, expected: &[(i32, i32)]| {
        let describe = describe_cells_on(LINES, Some(cell));
        let expected = describe(&cells(expected));
        on_cell(
            Check::new(
                format!("flips_in_direction(&board, {}, {}, Player::Yellow)", cell_text(cell), direction_text(direction)),
                move || (rules.flips_in_direction)(&board_from(LINES), cell, direction, Player::Yellow),
                expected,
                describe,
            ),
            LINES,
            cell,
        )
    };
    let cell = Cell { col: 2, row: 3 };
    // An empty square ends the line, even with a yellow disc beyond it.
    let gap = Cell { col: 3, row: 1 };
    vec![
        look(cell, Direction { col: 1, row: 0 }, &[(3, 3), (4, 3), (5, 3)]),
        look(cell, Direction { col: 1, row: 1 }, &[(3, 4)]),
        look(cell, Direction { col: -1, row: 1 }, &[]),
        look(cell, Direction { col: 0, row: -1 }, &[]),
        look(cell, Direction { col: -1, row: 0 }, &[]),
        look(gap, Direction { col: -1, row: 0 }, &[]),
    ]
}

fn flips_for(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, cell: Cell, player: Player, expected: &[(i32, i32)]| {
        let describe = describe_cells_on(drawing, Some(cell));
        let expected = describe(&cells(expected));
        on_cell(
            Check::new(format!("flips_for(&board, {}, Player::{player:?})", cell_text(cell)), move || (rules.flips_for)(&board_from(drawing), cell, player), expected, describe),
            drawing,
            cell,
        )
    };
    vec![
        find(LINES, Cell { col: 2, row: 3 }, Player::Yellow, &[(1, 2), (3, 3), (4, 3), (5, 3), (3, 4)]),
        find(START, Cell { col: 5, row: 4 }, Player::Yellow, &[(4, 4)]),
        find(START, Cell { col: 2, row: 3 }, Player::Yellow, &[(3, 3)]),
        find(START, Cell { col: 0, row: 0 }, Player::Purple, &[]),
    ]
}

fn legal_moves(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, player: Player, expected: &[(i32, i32)]| {
        let describe = describe_cells_on(drawing, None);
        let expected = describe(&cells(expected));
        on_board(Check::new(format!("legal_moves(&board, Player::{player:?})"), move || (rules.legal_moves)(&board_from(drawing), player), expected, describe), drawing)
    };
    vec![
        find(START, Player::Yellow, &[(3, 2), (2, 3), (5, 4), (4, 5)]),
        find(START, Player::Purple, &[(4, 2), (5, 3), (2, 4), (3, 5)]),
        find(ONE_ROW, Player::Yellow, &[(5, 3)]),
        find(BLOCKED, Player::Yellow, &[]),
    ]
}

fn count_discs(rules: Rules) -> Vec<Check> {
    [(START, 2, 2), (LINES, 4, 9), (FULL, 33, 31), (EMPTY, 0, 0)]
        .into_iter()
        .map(|(drawing, yellow, purple)| {
            on_board(
                check("count_discs(&board)", move || (rules.count_discs)(&board_from(drawing)), format!("DiscCounts {{ yellow: {yellow}, purple: {purple} }}")),
                drawing,
            )
        })
        .collect()
}

fn next_player(rules: Rules) -> Vec<Check> {
    [(START, Player::Yellow, Some(Player::Purple)), (BLOCKED, Player::Purple, Some(Player::Purple)), (ALL_YELLOW, Player::Yellow, None), (FULL, Player::Purple, None)]
        .into_iter()
        .map(|(drawing, player, expected)| {
            on_board(check(format!("next_player(&board, Player::{player:?})"), move || (rules.next_player)(&board_from(drawing), player), format!("{expected:?}")), drawing)
        })
        .collect()
}

fn most_flips(rules: Rules) -> Vec<Check> {
    [(GREEDY, Some(Cell { col: 0, row: 6 })), (LINES, Some(Cell { col: 2, row: 3 })), (BLOCKED, None)]
        .into_iter()
        .map(|(drawing, expected)| {
            on_board(check("most_flips(&board, Player::Yellow)", move || (rules.most_flips)(&board_from(drawing), Player::Yellow), format!("{expected:?}")), drawing)
        })
        .collect()
}

fn square_value(rules: Rules) -> Vec<Check> {
    [((7, 0), 10), ((6, 1), -2), ((0, 6), -2), ((3, 7), 1), ((2, 5), 0)]
        .into_iter()
        .map(|((col, row), value)| {
            let cell = Cell { col, row };
            check(format!("square_value({})", cell_text(cell)), move || (rules.square_value)(cell), value.to_string())
        })
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "piece_at",
            file: "step01_piece_at.rs",
            goal: "Find out what is on a square.",
            hint: "Off the board, board[row] panics, so check first: cell.row >= 0 && cell.row < SIZE as i32, and the same for cell.col. If that's false, return None. Otherwise board[cell.row as usize][cell.col as usize] is the square, and it's already an Option<Player>.",
            try_it: "The four discs in the middle appear: yellow discs and purple rings. The dots mark where you may play. For now that’s every empty square, and clicking does nothing yet.",
            checks: piece_at,
        },
        Step {
            name: "next_cell",
            file: "step02_next_cell.rs",
            goal: "Take one step from a cell in a direction.",
            hint: "Return a new Cell, with the column of cell plus the column of direction, and the same for the row: Cell { col: cell.col + direction.col, row: … }",
            try_it: "Press an arrow key: a white frame appears on the board. Press the arrow keys again: it moves from square to square.",
            checks: next_cell,
        },
        Step {
            name: "place_discs",
            file: "step03_place_discs.rs",
            goal: "Put a disc of one player on each of some cells.",
            hint: "let mut board = board; lets you change the board, which is your own copy. for cell in cells goes over the cells, and board[cell.row as usize][cell.col as usize] = Some(player); puts a disc on one. Return board at the end.",
            try_it: "Click an empty square, or press Enter on it: a disc appears there. The computer answers on the first free square from the top left. Nothing flips yet.",
            checks: place_discs,
        },
        Step {
            name: "flips_in_direction",
            file: "step04_flips_in_direction.rs",
            goal: "Find the discs that a new disc traps in one direction.",
            hint: "Keep the cell you are on in a variable: let mut current = cell;. Then for _ in 1..8 { current = next_cell(current, direction); … } walks one step each time round. Compare piece_at(board, current) with None and with Some(player), and use return inside the loop as soon as you know the answer.",
            try_it: "Click the square just left of the upper purple ring in the middle: the ring flips to yellow! Point at a square to see what a move there would flip. So far, only lines to the right of the new disc flip.",
            checks: flips_in_direction,
        },
        Step {
            name: "flips_for",
            file: "step05_flips_for.rs",
            goal: "Find the discs that a new disc traps in all eight directions.",
            hint: "for direction in DIRECTIONS loops over the directions. If flips is your Vec, flips.extend(cells) adds every cell of the Vec cells to it at once.",
            try_it: "Lines flip in every direction now. Find a move that flips discs in two directions at once.",
            checks: flips_for,
        },
        Step {
            name: "legal_moves",
            file: "step06_legal_moves.rs",
            goal: "List the empty squares where a player flips something.",
            hint: "Join a second test to the if with &&. flips_for(board, cell, player) lists the discs a disc there would flip: what does it hold when nothing flips? .is_empty() tells you.",
            try_it: "The dots only mark squares where something flips, and you can only play there. The computer plays by the rules too.",
            checks: legal_moves,
        },
        Step {
            name: "count_discs",
            file: "step07_count_discs.rs",
            goal: "Count the discs of each player.",
            hint: "Start with let mut counts = DiscCounts { yellow: 0, purple: 0 };. Loop over every row with for row in board, and over every square in it. match square { Some(Player::Yellow) => counts.yellow += 1, … } counts one more for the right player.",
            try_it: "The numbers at the top count the discs. Watch them jump with every move.",
            checks: count_discs,
        },
        Step {
            name: "next_player",
            file: "step08_next_player.rs",
            goal: "Find out whose turn it is, or that the game is over.",
            hint: "!legal_moves(board, other).is_empty() tells you whether the other player has a move. Check the other player first, then player, and return None last.",
            try_it: "Play a game to the end: when nobody can move, the game says who won. A player without a move passes, and the text under the board says so.",
            checks: next_player,
        },
        Step {
            name: "most_flips",
            file: "step09_most_flips.rs",
            goal: "Find the move that flips the most discs.",
            hint: "Before the loop: let mut best = None; and let mut best_count = 0;. For each move, flips_for(board, cell, player).len() is how many it flips. If that beats best_count, remember the move and its count: best = Some(cell);.",
            try_it: "Choose 1 player and Medium: the computer now flips as many discs as it can each turn. Does that make it good?",
            checks: most_flips,
        },
        Step {
            name: "square_value",
            file: "step10_square_value.rs",
            goal: "Tell how much a square is worth.",
            hint: "Write small helpers first, such as let is_edge = |n: i32| n == 0 || n == 7;. Then return 10 if is_edge(cell.col) && is_edge(cell.row), and so on, from the top of the list down.",
            try_it: "Choose Hard: the computer grabs corners and stays off the squares next to them. Can you still beat it?",
            checks: square_value,
        },
    ]
}
