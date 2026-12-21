//! The steps of Checkers, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{board_from, draw, draw_moves};
use crate::model::{Cell, Direction, Move, Piece, PieceCounts, Player};

const START: &str = "
. b . b . b . b
b . b . b . b .
. b . b . b . b
. . . . . . . .
. . . . . . . .
y . y . y . y .
. y . y . y . y
y . y . y . y .
";

/// A few pieces and kings, for looking things up.
const SCATTERED: &str = "
. b . . . . . .
. . . . . . . .
. . . y . B . .
. . . . b . . .
. . . . . y . .
y . . . . . . .
. . . . . . . y
Y . . . . . . .
";

/// Pieces with room to move, and pieces in the way.
const CROWDED: &str = "
. . . . . . . .
. . . . . . . .
. . . b . b . .
. . Y . . . . .
. . . . . . . .
y . . . y . . .
. y . . . . . .
. . y . . . . .
";

/// Plain pieces that can jump, or almost.
const JUMPY: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . b . b . . .
. . . y . . . .
b . b . y . b .
. y . . . y . .
. . . . . . . .
";

/// A blue piece and a blue king among yellow pieces.
const KINGS: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . y . . . y .
. . . b . B . .
. . y . y . . .
. . . . . . . .
. . . . . . . .
";

/// Each player has pieces that can jump, and others that can't.
const MUST_JUMP: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . b . . . b
. . y . . . y .
. . . . . . . .
. . . . . . . .
";

/// Blue has no pieces left.
const ONLY_YELLOW: &str = "
. . . . . . . .
. . . . . . . .
. . . Y . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . y
. . . . y . . .
";

/// The yellow piece is stuck: blue pieces block both ways.
const STUCK: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . b . . .
. . . . . b . b
. . . . . . y .
";

/// Blue can be jumped on Cell { col: 2, row: 3 }, but not on Cell { col: 0, row: 3 }.
const CAREFUL: &str = "
. . . . . . . .
. . . . . . . .
. b . . . . . .
. . . . . . . .
. . . y . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// Blue must jump. One jump is answered by the yellow king, the other isn't.
const TRADE: &str = "
. . . . . . . .
. . . . . . . .
. . . b . . . .
. . y . y . Y .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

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

/// A yellow piece that can jump a blue one.
const TAKING: &str = "
. . . . . . . .
. . . . . . . .
. b . . . . . .
y . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// A yellow piece one step from the far row.
const NEARLY_KING: &str = "
. . . . . . . .
. . y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// A blue piece one step from the far row, which for blue is the bottom one.
const NEARLY_BLUE_KING: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. b . . . . . .
. . . . . . . .
";

/// NEARLY_BLUE_KING after the move.
const BLUE_KING_AFTER: &str = "
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
B . . . . . . .
";

/// A yellow king on the far row, about to move away from it.
const KING_ON_TOP: &str = "
. Y . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
";

/// Shows the board a check is about.
fn on_board(check: Check, drawing: &str) -> Check {
    check.with_context("board", draw(&board_from(drawing), &[]))
}

fn cell_text(cell: Cell) -> String {
    format!("Cell {{ col: {}, row: {} }}", cell.col, cell.row)
}

fn piece_text(piece: Piece) -> String {
    format!("Piece {{ player: Player::{:?}, is_king: {} }}", piece.player, piece.is_king)
}

fn at(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn step(from: Cell, to: Cell) -> Move {
    Move { from, to, captured: None }
}

fn jump(from: Cell, to: Cell, captured: Cell) -> Move {
    Move { from, to, captured: Some(captured) }
}

/// One direction per line, sorted, because their order doesn't matter.
fn describe_directions(directions: &[Direction]) -> String {
    if directions.is_empty() {
        return "an empty Vec".into();
    }
    let mut lines: Vec<String> = directions.iter().map(|direction| format!("{direction:?}")).collect();
    lines.sort();
    lines.join("\n")
}

/// A move, one part per line, so that it fits the narrow panel.
fn move_text(mv: Move) -> String {
    let captured = mv.captured.map_or("None".to_owned(), |cell| format!("Some({})", cell_text(cell)));
    format!("Move {{\n    from: {},\n    to: {},\n    captured: {captured},\n}}", cell_text(mv.from), cell_text(mv.to))
}

/// The moves drawn on the board, and how many the list has.
fn describe_moves_on(drawing: &'static str) -> impl Fn(&Vec<Move>) -> String + 'static {
    move |moves: &Vec<Move>| {
        let noun = if moves.len() == 1 { "move" } else { "moves" };
        format!("{}\n({} {noun} in the list)", draw_moves(&board_from(drawing), moves), moves.len())
    }
}

/// One move drawn on the board, and its parts.
fn describe_move_on(drawing: &'static str) -> impl Fn(&Option<Move>) -> String + 'static {
    move |found: &Option<Move>| match found {
        Some(mv) => format!("{}\nSome({})", draw_moves(&board_from(drawing), &[*mv]), move_text(*mv)),
        None => "None".into(),
    }
}

fn is_dark_square(rules: Rules) -> Vec<Check> {
    [((1, 0), true), ((0, 0), false), ((0, 7), true), ((8, 1), false), ((-1, 2), false)]
        .into_iter()
        .map(|((col, row), expected)| {
            let cell = at(col, row);
            check(format!("is_dark_square({})", cell_text(cell)), move || (rules.is_dark_square)(cell), expected.to_string())
        })
        .collect()
}

fn start_board(rules: Rules) -> Vec<Check> {
    let square = move |call: &str, row: usize, col: usize| {
        let expected = format!("{:?}", board_from(START)[row][col]);
        check(call, move || (rules.start_board)()[row][col], expected)
    };
    vec![
        Check::new("start_board()", move || (rules.start_board)(), draw(&board_from(START), &[]), |board| draw(board, &[])),
        square("start_board()[0][1]", 0, 1),
        square("start_board()[7][0]", 7, 0),
        square("start_board()[5][1], a light square", 5, 1),
    ]
}

fn piece_at(rules: Rules) -> Vec<Check> {
    let find = move |col: i32, row: i32| {
        let cell = at(col, row);
        let expected = format!("{:?}", if (0..8).contains(&col) && (0..8).contains(&row) { board_from(SCATTERED)[row as usize][col as usize] } else { None });
        on_board(check(format!("piece_at(&board, {})", cell_text(cell)), move || (rules.piece_at)(&board_from(SCATTERED), cell), expected), SCATTERED)
    };
    vec![find(1, 0), find(0, 7), find(2, 3), find(8, 3), find(2, -1)]
}

fn forward_directions(rules: Rules) -> Vec<Check> {
    let up = vec![Direction { col: -1, row: -1 }, Direction { col: 1, row: -1 }];
    let down = vec![Direction { col: -1, row: 1 }, Direction { col: 1, row: 1 }];
    let both = [up.clone(), down.clone()].concat();
    [
        (Piece { player: Player::Yellow, is_king: false }, up),
        (Piece { player: Player::Blue, is_king: false }, down),
        (Piece { player: Player::Yellow, is_king: true }, both.clone()),
        (Piece { player: Player::Blue, is_king: true }, both),
    ]
    .into_iter()
    .map(|(piece, expected)| {
        Check::new(format!("forward_directions({})", piece_text(piece)), move || (rules.forward_directions)(piece), describe_directions(&expected), |directions: &Vec<Direction>| describe_directions(directions))
    })
    .collect()
}

fn simple_moves(rules: Rules) -> Vec<Check> {
    let find = move |cell: Cell, expected: Vec<Move>| {
        let describe = describe_moves_on(CROWDED);
        let expected = describe(&expected);
        on_board(Check::new(format!("simple_moves(&board, {})", cell_text(cell)), move || (rules.simple_moves)(&board_from(CROWDED), cell), expected, describe), CROWDED)
    };
    vec![
        find(at(4, 5), vec![step(at(4, 5), at(3, 4)), step(at(4, 5), at(5, 4))]),
        find(at(0, 5), vec![step(at(0, 5), at(1, 4))]),
        find(at(2, 7), vec![step(at(2, 7), at(3, 6))]),
        find(at(5, 2), vec![step(at(5, 2), at(4, 3)), step(at(5, 2), at(6, 3))]),
        find(at(2, 3), vec![step(at(2, 3), at(1, 2)), step(at(2, 3), at(1, 4)), step(at(2, 3), at(3, 4))]),
    ]
}

fn jumps_from(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, cell: Cell, expected: Vec<Move>| {
        let describe = describe_moves_on(drawing);
        let expected = describe(&expected);
        on_board(Check::new(format!("jumps_from(&board, {})", cell_text(cell)), move || (rules.jumps_from)(&board_from(drawing), cell), expected, describe), drawing)
    };
    vec![
        find(JUMPY, at(3, 4), vec![jump(at(3, 4), at(1, 2), at(2, 3)), jump(at(3, 4), at(5, 2), at(4, 3))]),
        find(JUMPY, at(1, 6), vec![]),
        find(JUMPY, at(5, 6), vec![jump(at(5, 6), at(7, 4), at(6, 5))]),
        find(KINGS, at(3, 4), vec![jump(at(3, 4), at(1, 6), at(2, 5)), jump(at(3, 4), at(5, 6), at(4, 5))]),
        find(KINGS, at(5, 4), vec![jump(at(5, 4), at(7, 2), at(6, 3)), jump(at(5, 4), at(3, 6), at(4, 5))]),
    ]
}

fn apply_move(rules: Rules) -> Vec<Check> {
    let make = move |drawing: &'static str, mv: Move, expected: &str| {
        let expected = draw(&board_from(expected), &[]);
        on_board(Check::new("apply_move(board, mv)", move || (rules.apply_move)(board_from(drawing), mv), expected, |board| draw(board, &[])), drawing)
            .with_context("mv", move_text(mv))
    };
    vec![
        make(TAKING, jump(at(0, 3), at(2, 1), at(1, 2)), ". . . . . . . .\n. . y . . . . ."),
        make(NEARLY_KING, step(at(2, 1), at(3, 0)), ". . . Y . . . ."),
        make(NEARLY_BLUE_KING, step(at(1, 6), at(0, 7)), BLUE_KING_AFTER),
        make(KING_ON_TOP, step(at(1, 0), at(0, 1)), ". . . . . . . .\nY . . . . . . ."),
    ]
}

fn legal_moves(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, player: Player, expected: Vec<Move>| {
        let describe = describe_moves_on(drawing);
        let expected = describe(&expected);
        on_board(Check::new(format!("legal_moves(&board, Player::{player:?})"), move || (rules.legal_moves)(&board_from(drawing), player), expected, describe), drawing)
    };
    vec![
        find(
            START,
            Player::Yellow,
            vec![
                step(at(0, 5), at(1, 4)),
                step(at(2, 5), at(1, 4)),
                step(at(2, 5), at(3, 4)),
                step(at(4, 5), at(3, 4)),
                step(at(4, 5), at(5, 4)),
                step(at(6, 5), at(5, 4)),
                step(at(6, 5), at(7, 4)),
            ],
        ),
        find(MUST_JUMP, Player::Yellow, vec![jump(at(2, 5), at(4, 3), at(3, 4))]),
        find(MUST_JUMP, Player::Blue, vec![jump(at(3, 4), at(1, 6), at(2, 5)), jump(at(7, 4), at(5, 6), at(6, 5))]),
        find(ONLY_YELLOW, Player::Blue, vec![]),
    ]
}

fn winner(rules: Rules) -> Vec<Check> {
    [(START, Player::Yellow, None), (ONLY_YELLOW, Player::Blue, Some(Player::Yellow)), (STUCK, Player::Yellow, Some(Player::Blue)), (STUCK, Player::Blue, None)]
        .into_iter()
        .map(|(drawing, player, expected)| {
            on_board(check(format!("winner(&board, Player::{player:?})"), move || (rules.winner)(&board_from(drawing), player), format!("{expected:?}")), drawing)
        })
        .collect()
}

fn count_pieces(rules: Rules) -> Vec<Check> {
    [(START, 12, 12), (SCATTERED, 5, 3), (EMPTY, 0, 0)]
        .into_iter()
        .map(|(drawing, yellow, blue)| {
            on_board(check("count_pieces(&board)", move || (rules.count_pieces)(&board_from(drawing)), format!("{:?}", PieceCounts { yellow, blue })), drawing)
        })
        .collect()
}

fn choose_move(rules: Rules) -> Vec<Check> {
    let choose = move |drawing: &'static str, random: f64, expected: Option<Move>| {
        let describe = describe_move_on(drawing);
        let expected = describe(&expected);
        on_board(Check::new(format!("choose_move(&board, Player::Blue, {random:?})"), move || (rules.choose_move)(&board_from(drawing), Player::Blue, random), expected, describe), drawing)
    };
    let safe = step(at(1, 2), at(0, 3));
    let free = jump(at(3, 2), at(1, 4), at(2, 3));
    vec![choose(CAREFUL, 0.0, Some(safe)), choose(CAREFUL, 0.99, Some(safe)), choose(TRADE, 0.0, Some(free)), choose(TRADE, 0.99, Some(free)), choose(ONLY_YELLOW, 0.5, None)]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "is_dark_square",
            file: "step01_is_dark_square.rs",
            goal: "Tell the dark squares from the light ones.",
            hint: "cell.col + cell.row is odd on every dark square, and x % 2 is the remainder when you divide x by 2: 1 for odd numbers. The cell is on the board when cell.col >= 0 && cell.col < SIZE as i32, and the same for cell.row. Join the tests with &&.",
            try_it: "The board turns into a checkerboard. The pieces come next: they go on the dark squares.",
            checks: is_dark_square,
        },
        Step {
            name: "start_board",
            file: "step02_start_board.rs",
            goal: "Put twelve pieces of each player on the board.",
            hint: "Inside the inner loop, is_dark_square(cell) tells you whether the square is dark. If it is and row < 3, put Some(Piece { player: Player::Blue, is_king: false }) there, and if it is and row >= 5, a yellow one. if, else if and else pick exactly one of them; join two tests with &&.",
            try_it: "Twelve pieces each appear: solid yellow ones at the bottom, blue rings at the top. You can’t pick any of them up yet.",
            checks: start_board,
        },
        Step {
            name: "piece_at",
            file: "step03_piece_at.rs",
            goal: "Find out what stands on a square.",
            hint: "Off the board, board[row] panics, so check first: cell.row >= 0 && cell.row < SIZE as i32, and the same for cell.col. If that's false, return None. Otherwise board[cell.row as usize][cell.col as usize] is the square, and it's already a Square: Some(piece) or None.",
            try_it: "Click one of your yellow pieces: it lifts up, ringed in white. It can’t go anywhere yet. With the keyboard: move with the arrow keys and press Enter.",
            checks: piece_at,
        },
        Step {
            name: "forward_directions",
            file: "step04_forward_directions.rs",
            goal: "List the directions in which a piece may move.",
            hint: "If piece.is_king, return all four directions: vec![Direction { col: -1, row: -1 }, …]. Otherwise, piece.player == Player::Yellow tells you whether the piece goes up (row: -1) or down (row: 1).",
            try_it: "Pick up one of your pieces: two small arrows point the way it may go. A king will get four.",
            checks: forward_directions,
        },
        Step {
            name: "simple_moves",
            file: "step05_simple_moves.rs",
            goal: "List the moves of a piece without a jump.",
            hint: "for direction in forward_directions(piece) goes through the directions. Inside, moves.push(Move { from: cell, to, captured: None }); adds a move, once you have checked is_dark_square(to) and piece_at(board, to).is_none().",
            try_it: "Pick up a piece: green rings mark where it can go. Click one, or drag the piece there. The computer moves too. Nobody can jump yet, so sooner or later the pieces get stuck.",
            checks: simple_moves,
        },
        Step {
            name: "jumps_from",
            file: "step06_jumps_from.rs",
            goal: "List the jumps of a piece.",
            hint: "In each direction, over is Cell { col: cell.col + direction.col, row: cell.row + direction.row }, and to is twice as far. if let Some(jumped) = piece_at(board, over) gets the piece on over out, if there is one: then jumped.player != piece.player tells you whether it's the other player's.",
            try_it: "Move a piece next to one of the other player’s, with an empty square behind it, and jump! The piece you jump over stays on the board for now: the next step takes it off. Jumping isn’t a must yet either.",
            checks: jumps_from,
        },
        Step {
            name: "apply_move",
            file: "step07_apply_move.rs",
            goal: "Take jumped pieces off the board, and crown kings.",
            hint: "if let Some(captured) = mv.captured { … } runs only for a jump, with the cell in captured: set that square to None. For the crown: the far row is 0 when the piece's player is Player::Yellow, and SIZE as i32 - 1 when it's Player::Blue.",
            try_it: "Jump a piece: now it comes off the board. Get a piece to the far row: it’s crowned king, with a crown on top, and can move and jump backwards too.",
            checks: apply_move,
        },
        Step {
            name: "legal_moves",
            file: "step08_legal_moves.rs",
            goal: "Allow only jumps when a piece can jump.",
            hint: "Collect the jumps in a Vec of their own: let mut jumps = Vec::new();. After the loops, if jumps.is_empty() { moves } else { jumps } is the one to return.",
            try_it: "When you can jump, only the pieces that can jump wear a ring, and the text under the board says you must. Leave a piece where the computer can jump it: it will.",
            checks: legal_moves,
        },
        Step {
            name: "winner",
            file: "step09_winner.rs",
            goal: "Find out whether the player to move has lost.",
            hint: "legal_moves(board, player).is_empty() tells you whether player has no move. Then the winner is the other player: Some(Player::Blue) when player is Player::Yellow, and Some(Player::Yellow) otherwise.",
            try_it: "Play a game to the end: when a player can’t move, the game says who won. Choose 2 under Players to play against a friend.",
            checks: winner,
        },
        Step {
            name: "count_pieces",
            file: "step10_count_pieces.rs",
            goal: "Count the pieces of each player.",
            hint: "Start with let mut counts = PieceCounts { yellow: 0, blue: 0 };. Loop over every row with for row in board, and over every square in it. if let Some(piece) = square gets the piece out, and match piece.player { Player::Yellow => counts.yellow += 1, … } counts one more for its player.",
            try_it: "The numbers at the top count each player’s pieces. Watch them drop as pieces are taken.",
            checks: count_pieces,
        },
        Step {
            name: "choose_move",
            file: "step11_choose_move.rs",
            goal: "Pick the move that is best after the other player’s answer.",
            hint: "Inside the loop over the replies: let counts = count_pieces(&apply_move(after, reply));, and the count for player is counts.of(player) as i32 - counts.of(other) as i32. score.min(count) is the lower of the two.",
            try_it: "Choose 1 player and Medium. The computer no longer walks into your jumps, and it jumps where you can’t jump back. Can you still beat it?",
            checks: choose_move,
        },
    ]
}
