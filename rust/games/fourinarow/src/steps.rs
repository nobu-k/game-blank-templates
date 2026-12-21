//! The steps of Four in a Row, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Cell, Disc, Win};

const EMPTY: &str = "";

/// Column 0 is full, and column 6 has room for one more.
const STACKED: &str = "
  Y . . . . . .
  R . . . . . R
  Y . . . . . Y
  R . . . . . R
  Y . Y . . . Y
  R . R Y . . R
";

const LINES: &str = "
  . . . R . . .
  . . R Y . . Y
  . R Y Y . . Y
  R R R R Y . Y
";

const ACROSS: &str = "
  . Y Y Y . . .
  . R R R R . .
";

const COLUMN: &str = "
  . . . . Y . .
  . . . . Y . .
  . . . R Y . .
  . R R R Y . .
";

const DIAGONAL: &str = "
  . . . . Y . .
  . . . Y R . .
  . . Y R R . .
  R Y R Y R . Y
";

const THREES: &str = "
  . . R . . . .
  . . Y Y Y . .
  . R R R Y . .
";

/// Red can win in column 3, where the disc falls to the bottom.
const LANDING: &str = "
  . . . . Y Y Y
  . . . . R R R
";

/// No four in a row anywhere.
const FULL: &str = "
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
";

/// Red to play. A red disc in column 6 makes four across.
const RED_CAN_WIN: &str = "
  . Y Y R Y Y .
  . R Y R R R .
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
";

/// Yellow to play, and yellow had better take column 6.
const YELLOW_MUST_BLOCK: &str = "
  . Y Y R Y Y .
  R R Y R R R .
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
";

/// Yellow to play, and only column 6 has room: right under red's win.
const YELLOW_IS_STUCK: &str = "
  Y Y R R Y Y .
  R R Y R R R .
  Y Y R R Y Y .
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
";

/// A board with column numbers across the top and row numbers down the side.
pub fn draw_board(board: &Board) -> String {
    let rows = draw(board).lines().enumerate().map(|(row, line)| format!("{row}  {line}")).collect::<Vec<_>>().join("\n");
    format!("   0 1 2 3 4 5 6\n{rows}")
}

/// Red begins, so it's red's turn whenever both have played equally often.
fn turn_of(board: &Board) -> Disc {
    let count = |disc: Disc| board.iter().flatten().filter(|&&space| space == Some(disc)).count();
    if count(Disc::Red) == count(Disc::Yellow) { Disc::Red } else { Disc::Yellow }
}

/// Shows the board a check is about, and whose turn it is there.
fn on_board(check: Check, drawing: &str, show_turn: bool) -> Check {
    let board = board_from(drawing);
    let check = check.with_context("board", draw_board(&board));
    if show_turn { check.with_context("whose turn", format!("{:?}", turn_of(&board))) } else { check }
}

/// One cell per line, sorted, because their order doesn't matter.
fn describe_cells(cells: &[Cell]) -> String {
    let mut lines: Vec<String> = cells.iter().map(|cell| format!("{cell:?}")).collect();
    lines.sort();
    if lines.is_empty() { "an empty Vec".to_owned() } else { lines.join("\n") }
}

fn describe_win(win: &Option<Win>) -> String {
    match win {
        Some(win) => format!("disc: {:?}\ncells:\n{}", win.disc, describe_cells(&win.cells)),
        None => "None".into(),
    }
}

fn lowest_empty_row(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, col: usize, expected: Option<usize>| {
        on_board(check(format!("lowest_empty_row(&board, {col})"), move || (rules.lowest_empty_row)(&board_from(drawing), col), format!("{expected:?}")), drawing, false)
    };
    vec![find(EMPTY, 3, Some(5)), find(STACKED, 2, Some(3)), find(STACKED, 0, None), find(STACKED, 6, Some(0))]
}

fn drop_disc(rules: Rules) -> Vec<Check> {
    let shown = |board: &Board| draw_board(board);
    let dropped = "
      Y . . . . . .
      R . . . . . R
      Y . . . . . Y
      R . R . . . R
      Y . Y . . . Y
      R . R Y . . R
    ";
    vec![
        on_board(
            Check::new("drop_disc(board, 3, Disc::Red)", move || (rules.drop_disc)(board_from(EMPTY), 3, Disc::Red), draw_board(&board_from(". . . R . . .")), shown),
            EMPTY,
            false,
        ),
        on_board(
            Check::new("drop_disc(board, 2, Disc::Red)", move || (rules.drop_disc)(board_from(STACKED), 2, Disc::Red), draw_board(&board_from(dropped)), shown),
            STACKED,
            false,
        ),
        on_board(
            Check::new(
                "drop_disc(board, 0, Disc::Yellow), where column 0 is full",
                move || (rules.drop_disc)(board_from(STACKED), 0, Disc::Yellow),
                draw_board(&board_from(STACKED)),
                shown,
            ),
            STACKED,
            false,
        ),
    ]
}

fn next_disc(rules: Rules) -> Vec<Check> {
    [(EMPTY, Disc::Red), (". . . R . . .", Disc::Yellow), (STACKED, Disc::Red), (YELLOW_MUST_BLOCK, Disc::Yellow)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("next_disc(&board)", move || (rules.next_disc)(&board_from(drawing)), format!("{expected:?}")), drawing, false))
        .collect()
}

fn valid_columns(rules: Rules) -> Vec<Check> {
    [(EMPTY, "[0, 1, 2, 3, 4, 5, 6]"), (STACKED, "[1, 2, 3, 4, 5, 6]"), (RED_CAN_WIN, "[0, 6]"), (FULL, "[]")]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("valid_columns(&board)", move || (rules.valid_columns)(&board_from(drawing)), expected), drawing, false))
        .collect()
}

fn line_of_four(rules: Rules) -> Vec<Check> {
    let walk = move |start: Cell, direction: Cell, expected: Vec<Cell>| {
        let call = format!("line_of_four(&board, {start:?}, {direction:?})");
        let run = move || (rules.line_of_four)(&board_from(LINES), start, direction);
        on_board(Check::new(call, run, describe_cells(&expected), |cells: &Vec<Cell>| describe_cells(cells)), LINES, false)
    };
    let cell = |col, row| Cell { col, row };
    vec![
        walk(cell(0, 5), cell(1, 0), vec![cell(0, 5), cell(1, 5), cell(2, 5), cell(3, 5)]),
        walk(cell(1, 5), cell(1, 0), vec![]),
        walk(cell(0, 5), cell(1, -1), vec![cell(0, 5), cell(1, 4), cell(2, 3), cell(3, 2)]),
        walk(cell(5, 0), cell(0, 1), vec![]),
        walk(cell(6, 3), cell(0, 1), vec![]),
    ]
}

fn winner(rules: Rules) -> Vec<Check> {
    let win = |disc: Disc, cells: [(i32, i32); 4]| describe_win(&Some(Win { disc, cells: cells.map(|(col, row)| Cell { col, row }).to_vec() }));
    [
        (ACROSS, win(Disc::Red, [(1, 5), (2, 5), (3, 5), (4, 5)])),
        (COLUMN, win(Disc::Yellow, [(4, 2), (4, 3), (4, 4), (4, 5)])),
        (DIAGONAL, win(Disc::Yellow, [(1, 5), (2, 4), (3, 3), (4, 2)])),
        (THREES, "None".to_owned()),
        (FULL, "None".to_owned()),
    ]
    .into_iter()
    .map(|(drawing, expected)| on_board(Check::new("winner(&board)", move || (rules.winner)(&board_from(drawing)), expected, describe_win), drawing, false))
    .collect()
}

fn is_full(rules: Rules) -> Vec<Check> {
    [(EMPTY, false), (STACKED, false), (YELLOW_IS_STUCK, false), (FULL, true)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("is_full(&board)", move || (rules.is_full)(&board_from(drawing)), expected.to_string()), drawing, false))
        .collect()
}

fn winning_column(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, disc: Disc, expected: Option<usize>| {
        on_board(
            check(format!("winning_column(&board, Disc::{disc:?})"), move || (rules.winning_column)(&board_from(drawing), disc), format!("{expected:?}")),
            drawing,
            false,
        )
    };
    vec![
        find(THREES, Disc::Red, Some(0)),
        find(THREES, Disc::Yellow, Some(1)),
        find(LANDING, Disc::Red, Some(3)),
        find(LANDING, Disc::Yellow, None),
        find(EMPTY, Disc::Red, None),
    ]
}

fn minimax(rules: Rules) -> Vec<Check> {
    let value = move |drawing: &'static str, disc: Disc, depth: u32, expected: i32| {
        on_board(
            check(format!("minimax(&board, Disc::{disc:?}, {depth})"), move || (rules.minimax)(&board_from(drawing), disc, depth), expected.to_string()),
            drawing,
            drawing != FULL,
        )
    };
    vec![
        value(RED_CAN_WIN, Disc::Red, 1, 1),
        value(YELLOW_MUST_BLOCK, Disc::Red, 2, 0),
        value(YELLOW_IS_STUCK, Disc::Yellow, 1, 0),
        value(YELLOW_IS_STUCK, Disc::Yellow, 2, -1),
        value(FULL, Disc::Red, 4, 0),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "lowest_empty_row",
            file: "step01_lowest_empty_row.rs",
            goal: "Find the row where a dropped disc lands.",
            hint: "Count down: for row in (0..ROWS).rev() starts at the bottom row, 5. The first row where board[row][col].is_none() is the answer: return Some(row). After the loop, return None.",
            try_it: "Move the mouse over a column: a faint disc shows at the bottom, where it would land. Clicking does nothing yet.",
            checks: lowest_empty_row,
        },
        Step {
            name: "drop_disc",
            file: "step02_drop_disc.rs",
            goal: "Drop a disc into a column.",
            hint: "let mut board = board; lets you change the board. if let Some(row) = lowest_empty_row(&board, col) { ... } runs only when the column has room, with row set to where the disc lands: put Some(disc) into board[row][col] there. Return board at the end, changed or not.",
            try_it: "Click a column or press a key from 1 to 7: a disc drops in and lands on top of the others. They're all red for now.",
            checks: drop_disc,
        },
        Step {
            name: "next_disc",
            file: "step03_next_disc.rs",
            goal: "Find out whose turn it is.",
            hint: "Make two counters, let mut reds = 0; and let mut yellows = 0;. for row in board { for space in row { ... } } goes over every space, and space == Some(Disc::Red) tells whether one holds a red disc.",
            try_it: "Red and yellow take turns now. Choose 2 players and play both sides. With 1 player, the computer can't find a free column yet.",
            checks: next_disc,
        },
        Step {
            name: "valid_columns",
            file: "step04_valid_columns.rs",
            goal: "List the columns that still have room.",
            hint: "A column has room as long as its top space, board[0][col], is None. Make an empty Vec with let mut columns = Vec::new();, loop with for col in 0..COLS, and columns.push(col) the ones with room.",
            try_it: "Choose 1 player and Easy: the computer answers each of your discs with a yellow one, in a random column. Nobody wins yet, not even with four in a row.",
            checks: valid_columns,
        },
        Step {
            name: "line_of_four",
            file: "step05_line_of_four.rs",
            goal: "Tell whether four cells in a line hold the same disc.",
            hint: "For step in 0..4, the cell step steps away is Cell { col: start.col + step * direction.col, row: start.row + step * direction.row }. Write a little closure that gives the space at a cell, or None off the board: usize::try_from(cell.row).ok() turns a negative row into None, and board.get(row) and .get(col) give None for numbers that are too big.",
            try_it: "Get four in a row: they light up. The game still goes on, though.",
            checks: line_of_four,
        },
        Step {
            name: "winner",
            file: "step06_winner.rs",
            goal: "Find who has four in a row, and where.",
            hint: "Loop over the rows with for row in 0..ROWS, and inside that over the columns. let Some(disc) = board[row][col] else { continue }; skips the empty spaces. Then loop with for direction in DIRECTIONS. Cell { col: col as i32, row: row as i32 } is the cell to start at. As soon as line_of_four gives four cells, return Some(Win { disc, cells }).",
            try_it: "Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.",
            checks: winner,
        },
        Step {
            name: "is_full",
            file: "step07_is_full.rs",
            goal: "Tell whether every space has a disc.",
            hint: "You already have a function that lists the columns with room. How long is that Vec when the board is full? .len() or .is_empty() tells you.",
            try_it: "Fill the board without four in a row: the game ends in a draw, and Draws counts it. One way: choose 2 players and press 1 3 2 4 5 7 6, six times over.",
            checks: is_full,
        },
        Step {
            name: "winning_column",
            file: "step08_winning_column.rs",
            goal: "Find a column that wins at once.",
            hint: "for col in valid_columns(board) loops over the columns with room. drop_disc(*board, col, disc) makes the board after that move from a copy of board, and winner tells you whether it has four in a row. if let Some(won) = winner(&after) gets the Win out, and won.disc says whose four they are.",
            try_it: "Choose 1 player and Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.",
            checks: winning_column,
        },
        Step {
            name: "minimax",
            file: "step09_minimax.rs",
            goal: "Look a few discs ahead, as if both players play their best.",
            hint: "Collect the results in a Vec: let mut results = Vec::new(); and results.push(...) in a for loop. *results.iter().max().unwrap() is the highest number, and min works the same. A panic at unwrap() means results was empty because the board was full, and \"attempt to subtract with overflow\" means depth was already 0: check point 2. A stack overflow or a game that hangs means the function doesn't stop calling itself: check points 1 and 2, and that you pass depth - 1.",
            try_it: "Choose Hard and try to beat it. It never leaves you a winning spot right above its disc, and it sets traps of its own.",
            checks: minimax,
        },
    ]
}
