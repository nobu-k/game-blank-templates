//! The steps of SameGame, in order, with the checks that tell when each one works.

use std::collections::BTreeMap;

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw};
use crate::model::{Board, Cell, GameState, Tile, Turn};

const BOARD: &str = "board (row 0 is the bottom row)";

fn small() -> Board {
    board_from(
        "
3 . 0
0 1 2",
    )
}

fn mixed() -> Board {
    board_from(
        "
2 1 0 1
0 1 1 2
1 1 0 1",
    )
}

fn winding() -> Board {
    board_from(
        "
1 1 1 0 1
1 0 1 0 1
1 0 1 1 1
0 0 2 2 0",
    )
}

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // checks describe what a function returned: a Vec
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort();
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

fn on_board(check: Check, board: &Board) -> Check {
    check.with_context(BOARD, draw(board, None))
}

const A: Tile = Tile { id: 0, color: 1 };
const B: Tile = Tile { id: 1, color: 2 };
const C: Tile = Tile { id: 2, color: 1 };

#[allow(clippy::ptr_arg)]
fn names(tiles: &Vec<Tile>) -> String {
    let names: Vec<&str> = tiles.iter().map(|tile| ["a", "b", "c"][tile.id as usize]).collect();
    format!("[{}]", names.join(", "))
}

fn state(past: &[u32], present: u32) -> GameState {
    let turn = |score| Turn { board: small(), score, is_record: false };
    GameState { colors: 4, best: BTreeMap::from([(3, 0), (4, 99), (5, 0)]), past: past.iter().map(|&score| turn(score)).collect(), present: turn(present) }
}

fn describe_state(state: &GameState) -> String {
    let past: Vec<String> = state.past.iter().map(|turn| turn.score.to_string()).collect();
    let past = if past.is_empty() { "none".to_owned() } else { past.join(", ") };
    format!("past scores: {past}\npresent score: {}\nbest score: {}", state.present.score, state.best[&4])
}

fn random_color(rules: Rules) -> Vec<Check> {
    [(4, 0.0, "0"), (4, 0.5, "2"), (4, 0.99, "3"), (3, 0.5, "1")]
        .into_iter()
        .map(|(colors, random, expected)| check(format!("random_color({colors}, {random:?})"), move || (rules.random_color)(colors, random), expected))
        .collect()
}

fn tile_at(rules: Rules) -> Vec<Check> {
    let board = small();
    [(0, 0, Some(board[0][0])), (2, 1, Some(board[2][1])), (1, 1, None), (-1, 0, None), (99, 0, None), (0, -1, None)]
        .into_iter()
        .map(|(col, row, expected)| {
            let board = board.clone();
            on_board(
                check(format!("tile_at(&board, Cell {{ col: {col}, row: {row} }})"), move || (rules.tile_at)(&board, cell(col, row)), format!("{expected:?}")),
                &small(),
            )
        })
        .collect()
}

fn remove_from_column(rules: Rules) -> Vec<Check> {
    let remove = move |column: Vec<Tile>, tiles: Vec<Tile>| move || (rules.remove_from_column)(&column, &tiles);
    vec![
        Check::new("remove_from_column(&[a, b, c], &[b])", remove(vec![A, B, C], vec![B]), "[a, c]", names),
        Check::new("remove_from_column(&[a, b, c], &[a]), where a and c have the same color", remove(vec![A, B, C], vec![A]), "[b, c]", names),
        Check::new("remove_from_column(&[a, b], &[a, b, c])", remove(vec![A, B], vec![A, B, C]), "[]", names),
        Check::new("remove_from_column(&[a, b], &[c])", remove(vec![A, B], vec![C]), "[a, b]", names),
    ]
}

fn neighbors_of(rules: Rules) -> Vec<Check> {
    vec![
        Check::new(
            "neighbors_of(Cell { col: 2, row: 3 })",
            move || (rules.neighbors_of)(cell(2, 3)),
            describe_cells(&vec![cell(1, 3), cell(3, 3), cell(2, 2), cell(2, 4)]),
            describe_cells,
        ),
        Check::new(
            "neighbors_of(Cell { col: 0, row: 0 })",
            move || (rules.neighbors_of)(cell(0, 0)),
            describe_cells(&vec![cell(-1, 0), cell(1, 0), cell(0, -1), cell(0, 1)]),
            describe_cells,
        ),
    ]
}

fn matching_neighbors(rules: Rules) -> Vec<Check> {
    [(cell(1, 1), vec![cell(2, 1), cell(1, 0), cell(1, 2)]), (cell(0, 0), vec![cell(1, 0)]), (cell(3, 2), vec![])]
        .into_iter()
        .map(|(start, expected)| {
            let board = mixed();
            on_board(
                Check::new(
                    format!("matching_neighbors(&board, {start:?})"),
                    move || (rules.matching_neighbors)(&board, start),
                    describe_cells(&expected),
                    describe_cells,
                ),
                &mixed(),
            )
        })
        .collect()
}

fn group_at(rules: Rules) -> Vec<Check> {
    [
        (mixed(), cell(0, 0), ". 1 . .\n. 1 1 .\n1 1 . .", 5),
        (winding(), cell(0, 1), "1 1 1 . 1\n1 . 1 . 1\n1 . 1 1 1\n. . . . .", 11),
        (mixed(), cell(3, 0), ". . . .\n. . . .\n. . . 1", 1),
        (mixed(), cell(0, 9), ". . . .\n. . . .\n. . . .", 0),
    ]
    .into_iter()
    .map(|(board, start, picture, size)| {
        let shown = board.clone();
        let described = board.clone();
        on_board(
            Check::new(
                format!("group_at(&board, {start:?})"),
                move || (rules.group_at)(&board, start),
                format!("{picture}\n({size} in the Vec)"),
                move |group: &Vec<Tile>| format!("{}\n({} in the Vec)", draw(&described, Some(group)), group.len()),
            ),
            &shown,
        )
    })
    .collect()
}

fn is_removable(rules: Rules) -> Vec<Check> {
    vec![
        check("is_removable(&[a])", move || (rules.is_removable)(&[A]), "false"),
        check("is_removable(&[a, c])", move || (rules.is_removable)(&[A, C]), "true"),
        check("is_removable(&[])", move || (rules.is_removable)(&[]), "false"),
    ]
}

fn close_gaps(rules: Rules) -> Vec<Check> {
    let gaps = board_from(
        "
1 . 2 .
0 . 1 .",
    );
    let shown = gaps.clone();
    vec![
        on_board(Check::new("close_gaps(board)", move || (rules.close_gaps)(gaps.clone()), "1 2\n0 1", |board| draw(board, None)), &shown),
        on_board(Check::new("close_gaps(board)", move || (rules.close_gaps)(small()), draw(&small(), None), |board| draw(board, None)), &small()),
    ]
}

fn count_tiles(rules: Rules) -> Vec<Check> {
    vec![
        on_board(check("count_tiles(&board)", move || (rules.count_tiles)(&small()), "5"), &small()),
        on_board(check("count_tiles(&board)", move || (rules.count_tiles)(&mixed()), "12"), &mixed()),
        check("count_tiles(&vec![])", move || (rules.count_tiles)(&vec![]), "0"),
    ]
}

fn group_score(rules: Rules) -> Vec<Check> {
    [(3, "1"), (2, "0"), (5, "9"), (12, "100")]
        .into_iter()
        .map(|(size, points)| check(format!("group_score({size})"), move || (rules.group_score)(size), points))
        .collect()
}

fn has_moves(rules: Rules) -> Vec<Check> {
    let on = move |drawing: &str, expected: &str| {
        let board = board_from(drawing);
        let shown = board.clone();
        on_board(check("has_moves(&board)", move || (rules.has_moves)(&board), expected), &shown)
    };
    vec![
        on("0 1 0\n1 0 1", "false"),
        on("0 1 2\n1 2 2", "true"),
        on("0 1 2\n1 0 2", "true"),
        check("has_moves(&vec![])", move || (rules.has_moves)(&vec![]), "false"),
    ]
}

fn clamp_cell(rules: Rules) -> Vec<Check> {
    let mut checks: Vec<Check> = [(cell(2, 1), cell(2, 1)), (cell(3, 0), cell(2, 0)), (cell(1, 5), cell(1, 0)), (cell(-1, -1), cell(0, 0))]
        .into_iter()
        .map(|(start, expected)| {
            on_board(check(format!("clamp_cell(&board, {start:?})"), move || (rules.clamp_cell)(&small(), start), format!("{expected:?}")), &small())
        })
        .collect();
    checks.push(check("clamp_cell(&vec![], Cell { col: 3, row: 3 })", move || (rules.clamp_cell)(&vec![], cell(3, 3)), format!("{:?}", cell(0, 0))));
    checks
}

fn undo(rules: Rules) -> Vec<Check> {
    vec![
        Check::new(
            "undo(state), where the scores were 0, 4 and 13",
            move || (rules.undo)(state(&[0, 4], 13)),
            "past scores: 0\npresent score: 4\nbest score: 99",
            describe_state,
        ),
        Check::new(
            "undo(undo(state))",
            move || (rules.undo)((rules.undo)(state(&[0, 4], 13))),
            "past scores: none\npresent score: 0\nbest score: 99",
            describe_state,
        ),
        Check::new(
            "undo(state), where past is empty",
            move || (rules.undo)(state(&[], 0)),
            "past scores: none\npresent score: 0\nbest score: 99",
            describe_state,
        ),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "random_color",
            file: "step01_random_color.rs",
            goal: "Give every tile a random color.",
            hint: "Rust only multiplies numbers of the same type. colors as f64 turns colors into an f64, and as u8 turns an f64 back into a u8, dropping everything after the decimal point.",
            try_it: "The board is full of colors. Press New game for another one.",
            checks: random_color,
        },
        Step {
            name: "tile_at",
            file: "step02_tile_at.rs",
            goal: "Find the tile at a column and row.",
            hint: "First return None if cell.col or cell.row is below 0. Then board.get(cell.col as usize) gives Some(column), or None if there's no such column; column.get(...) works the same way. A ? after an Option returns None from the function when it's None. .copied() turns an Option<&Tile> into an Option<Tile>.",
            try_it: "Move the mouse over the board: the tile under it lights up.",
            checks: tile_at,
        },
        Step {
            name: "remove_from_column",
            file: "step03_remove_from_column.rs",
            goal: "Take tiles out of a column.",
            hint: "Make a new Vec with Vec::new(), go over the column with for tile in column, and push the tiles that stay. tiles.contains(tile) tells you whether a tile has to go.",
            try_it: "Click some tiles: they disappear, and the ones above fall down.",
            checks: remove_from_column,
        },
        Step {
            name: "neighbors_of",
            file: "step04_neighbors_of.rs",
            goal: "List the four cells around a cell.",
            hint: "The cell on the left is Cell { col: cell.col - 1, row: cell.row }. vec![a, b, c, d] makes a Vec of four.",
            try_it: "Move the mouse over the board: a plus lights up. Click to blast it away! The text under the board still thinks it's all one color. You'll fix that next.",
            checks: neighbors_of,
        },
        Step {
            name: "matching_neighbors",
            file: "step05_matching_neighbors.rs",
            goal: "Keep only the neighbors of the same color.",
            hint: "let Some(tile) = tile_at(board, cell) else { return Vec::new() }; gets the tile, or returns early if there's none. Then go over neighbors_of(cell) and push each neighbor whose tile_at is Some(other) with other.color == tile.color.",
            try_it: "Move the mouse over the board: now only neighbors of the same color light up, but never further than one step away.",
            checks: matching_neighbors,
        },
        Step {
            name: "group_at",
            file: "step06_group_at.rs",
            goal: "Follow the matching neighbors until you have the whole group.",
            hint: "In visit: let Some(tile) = tile_at(board, cell) else { return }; then if group.contains(&tile) { return }, then group.push(tile), and finally for neighbor in matching_neighbors(board, cell) { visit(board, neighbor, group) }. In group_at: let mut group = Vec::new(); visit(board, start, &mut group); group",
            try_it: "Whole groups light up, however they twist and turn. Click a big one. This is SameGame!",
            checks: group_at,
        },
        Step {
            name: "is_removable",
            file: "step07_is_removable.rs",
            goal: "Allow only groups of two or more tiles.",
            hint: "One character is enough.",
            try_it: "Single tiles no longer light up, and clicking them does nothing.",
            checks: is_removable,
        },
        Step {
            name: "close_gaps",
            file: "step08_close_gaps.rs",
            goal: "Take the empty columns off the board.",
            hint: "let mut board = board; lets you change the board. Then board.retain(|column| ...) keeps the columns for which the test is true. column.is_empty() tells whether a column is empty.",
            try_it: "Clear a whole column: the rest slides over to fill the gap. It's quickest with 3 colors.",
            checks: close_gaps,
        },
        Step {
            name: "count_tiles",
            file: "step09_count_tiles.rs",
            goal: "Count the tiles that are left.",
            hint: "let mut total = 0; then add column.len() for every column in the board, and return total.",
            try_it: "The Tiles number at the top counts down as you play.",
            checks: count_tiles,
        },
        Step {
            name: "group_score",
            file: "step10_group_score.rs",
            goal: "Give points for a group.",
            hint: "A usize can't go below 0, so check size < 2 before you subtract. size - 2 is a usize; as u32 turns it into a u32. x * x, or x.pow(2), is x times x.",
            try_it: "You can score now! The text under the board shows what a group is worth before you click it.",
            checks: group_score,
        },
        Step {
            name: "has_moves",
            file: "step11_has_moves.rs",
            goal: "Find out whether the game is over.",
            hint: "for (col, column) in board.iter().enumerate() goes over the columns with their numbers, and for row in 0..column.len() over the rows. Cell { col: col as i32, row: row as i32 } turns them into a Cell. As soon as matching_neighbors(board, that cell) isn't empty, return true. After the loops, return false.",
            try_it: "Play until no groups are left. The game tells you it's over and remembers your best score.",
            checks: has_moves,
        },
        Step {
            name: "clamp_cell",
            file: "step12_clamp_cell.rs",
            goal: "Keep the keyboard cursor on the tiles.",
            hint: "x.clamp(low, high) keeps x between low and high. The last column is board.len() as i32 - 1. Check board.is_empty() before you look up a column, and remember that a column's height can be 1: then the only row is 0.",
            try_it: "Click the board once, then play with the arrow keys and Enter. No mouse needed.",
            checks: clamp_cell,
        },
        Step {
            name: "undo",
            file: "step13_undo.rs",
            goal: "Go back one turn.",
            hint: "let mut state = state; lets you change the state. state.past.pop() takes the last turn off past and gives Some(turn), or None if past was empty. if let Some(turn) = state.past.pop() { ... } runs only when there was one.",
            try_it: "Remove a few groups, then press Undo: the tiles come flying back.",
            checks: undo,
        },
    ]
}
