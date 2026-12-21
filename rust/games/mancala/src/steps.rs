//! The steps of Mancala, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{MoveKind, board_from, draw_board, move_kind, pit_numbers, pits_with_stones, play_out};
use crate::model::{Board, Player, Sowing};

const START: &str = "
       4   4   4   4   4   4
   0                           0
       4   4   4   4   4   4";

// Purple's pit 11 and green's pit 5 hold enough stones to go round a corner
// and past the other player's store.
const LONG: &str = "
       1  10   0   2   3   1
   5                           6
       2   0   3   1   4   9";

// Pit 3 holds 13 stones: they go all the way round.
const LAP: &str = "
       2   1   0   3   1   2
   6                           7
       1   0   2  13   5   5";

const SOWN: &str = "
       2   0   5   3   1   4
   6                          10
       1   0   1   4   2   0";

const GREEN_EMPTY: &str = "
       3   0   2   5   1   0
  20                          17
       0   0   0   0   0   0";

const PURPLE_EMPTY: &str = "
       0   0   0   0   0   0
  15                          21
       2   0   1   0   4   5";

const ONE_LEFT_EACH: &str = "
       0   0   1   0   0   0
  22                          24
       0   0   0   0   0   1";

const SWEPT: &str = "
       0   0   0   0   0   0
  23                          25
       0   0   0   0   0   0";

// Pit 0 captures, pit 2 lands in the store, and pit 4 does neither.
const CHOICES: &str = "
       2   5   4   1   3   2
  12                          11
       1   0   4   0   3   0";

// Pit 0 captures; pits 3 and 5 do neither.
const CAPTURE_ONLY: &str = "
       3   6   2   4   1   2
  10                          11
       1   0   0   5   0   3";

// For purple: pit 7 captures, pit 10 lands in the store, pit 11 neither.
const PURPLE_CHOICES: &str = "
       0   5   3   0   0   2
   9                          11
       3   2   4   6   1   2";

const NEITHER: &str = "
       3   2   4   1   3   2
  10                          12
       0   0   0   2   4   5";

/// Shows the pit numbers with a check.
fn numbered(check: Check) -> Check {
    check.with_context("pit numbers", pit_numbers())
}

/// Shows the board a check is about, with one pit or store marked.
fn on_board(check: Check, drawing: &str, marked: Option<usize>) -> Check {
    let label = match marked {
        Some(pit) => format!("board (pit {pit} is marked [ ])"),
        None => "board".to_owned(),
    };
    check.with_context(label, draw_board(&board_from(drawing), marked))
}

/// Sorted, since the order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_pits(pits: &Vec<usize>) -> String {
    let mut pits = pits.clone();
    pits.sort();
    format!("{pits:?}")
}

fn describe_sowing(sowing: &Sowing) -> String {
    format!("{}\nlast: {}", draw_board_checked(&sowing.board, sowing.last), sowing.last)
}

/// The board with last marked, if last is on the board.
fn draw_board_checked(board: &Board, last: usize) -> String {
    draw_board(board, if last < 14 { Some(last) } else { None })
}

fn describe_board(board: &Board) -> String {
    draw_board(board, None)
}

fn pits_of(rules: Rules) -> Vec<Check> {
    vec![
        numbered(Check::new("pits_of(Player::Green)", move || (rules.pits_of)(Player::Green), "[0, 1, 2, 3, 4, 5]", describe_pits)),
        numbered(Check::new("pits_of(Player::Purple)", move || (rules.pits_of)(Player::Purple), "[7, 8, 9, 10, 11, 12]", describe_pits)),
    ]
}

fn store_of(rules: Rules) -> Vec<Check> {
    vec![
        numbered(check("store_of(Player::Green)", move || (rules.store_of)(Player::Green), "6")),
        numbered(check("store_of(Player::Purple)", move || (rules.store_of)(Player::Purple), "13")),
    ]
}

fn next_pit(rules: Rules) -> Vec<Check> {
    [(3, Player::Green, 4), (5, Player::Green, 6), (5, Player::Purple, 7), (13, Player::Purple, 0), (12, Player::Green, 0)]
        .into_iter()
        .map(|(pit, player, expected)| numbered(check(format!("next_pit({pit}, Player::{player:?})"), move || (rules.next_pit)(pit, player), expected.to_string())))
        .collect()
}

fn sow(rules: Rules) -> Vec<Check> {
    [(START, 2, Player::Green), (LONG, 11, Player::Purple), (LONG, 5, Player::Green), (LAP, 3, Player::Green)]
        .into_iter()
        .map(|(drawing, pit, player)| {
            let board = board_from(drawing);
            let (sown, last) = play_out(&board, pit, player);
            let expected = describe_sowing(&Sowing { board: sown, last });
            on_board(Check::new(format!("sow(board, {pit}, Player::{player:?})"), move || (rules.sow)(board, pit, player), expected, describe_sowing), drawing, Some(pit))
        })
        .collect()
}

fn is_extra_turn(rules: Rules) -> Vec<Check> {
    [(6, Player::Green, true), (13, Player::Purple, true), (13, Player::Green, false), (6, Player::Purple, false), (5, Player::Green, false)]
        .into_iter()
        .map(|(last, player, expected)| numbered(check(format!("is_extra_turn({last}, Player::{player:?})"), move || (rules.is_extra_turn)(last, player), expected.to_string())))
        .collect()
}

fn opposite_pit(rules: Rules) -> Vec<Check> {
    [(0, 12), (4, 8), (12, 0), (9, 3)]
        .into_iter()
        .map(|(pit, expected)| numbered(check(format!("opposite_pit({pit})"), move || (rules.opposite_pit)(pit), expected.to_string())))
        .collect()
}

fn capture(rules: Rules) -> Vec<Check> {
    let after = move |last: usize, player: Player, expected: Board| {
        on_board(
            Check::new(format!("capture(board, {last}, Player::{player:?})"), move || (rules.capture)(board_from(SOWN), last, player), describe_board(&expected), describe_board),
            SOWN,
            Some(last),
        )
    };
    vec![
        after(
            2,
            Player::Green,
            board_from(
                "
               2   0   0   3   1   4
           6                          16
               1   0   0   4   2   0",
            ),
        ),
        after(
            8,
            Player::Purple,
            board_from(
                "
               2   0   5   3   0   4
           9                          10
               1   0   1   4   0   0",
            ),
        ),
        after(3, Player::Green, board_from(SOWN)),
        after(8, Player::Green, board_from(SOWN)),
        // Not in the web version: in Rust, opposite_pit(13) is 12 - 13, which
        // stops the program. This finds that here, not in the game.
        after(13, Player::Purple, board_from(SOWN)),
    ]
}

fn is_over(rules: Rules) -> Vec<Check> {
    [(START, false), (GREEN_EMPTY, true), (PURPLE_EMPTY, true), (ONE_LEFT_EACH, false)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("is_over(&board)", move || (rules.is_over)(&board_from(drawing)), expected.to_string()), drawing, None))
        .collect()
}

fn sweep(rules: Rules) -> Vec<Check> {
    let after = move |drawing: &'static str, expected: Board| {
        on_board(Check::new("sweep(board)", move || (rules.sweep)(board_from(drawing)), describe_board(&expected), describe_board), drawing, None)
    };
    vec![
        after(
            GREEN_EMPTY,
            board_from(
                "
               0   0   0   0   0   0
          31                          17
               0   0   0   0   0   0",
            ),
        ),
        after(
            PURPLE_EMPTY,
            board_from(
                "
               0   0   0   0   0   0
          15                          33
               0   0   0   0   0   0",
            ),
        ),
        after(SWEPT, board_from(SWEPT)),
    ]
}

fn winner(rules: Rules) -> Vec<Check> {
    const PURPLE_WINS: &str = "
               0   0   0   0   0   0
          28                          20
               0   0   0   0   0   0";
    const DRAW: &str = "
               0   0   0   0   0   0
          24                          24
               0   0   0   0   0   0";
    [(SWEPT, Some(Player::Green)), (PURPLE_WINS, Some(Player::Purple)), (DRAW, None)]
        .into_iter()
        .map(|(drawing, expected)| on_board(check("winner(&board)", move || (rules.winner)(&board_from(drawing)), format!("{expected:?}")), drawing, None))
        .collect()
}

/// What kind of pit the computer picked, since more than one may be right.
fn describe_choice(board: Board, player: Player) -> impl Fn(&Option<usize>) -> String {
    move |pit| {
        let Some(pit) = *pit else { return "None".into() };
        if pits_with_stones(&board, player).contains(&pit) {
            return match move_kind(&board, pit, player) {
                MoveKind::Again => "a pit that gives another turn".into(),
                MoveKind::Capture => "a pit that captures".into(),
                MoveKind::Plain => "a pit that does neither".into(),
            };
        }
        let own = if player == Player::Green { pit <= 5 } else { (7..=12).contains(&pit) };
        if own { format!("Some({pit}), which is empty") } else { format!("Some({pit}), which is not one of {player:?}'s pits") }
    }
}

fn choose_move(rules: Rules) -> Vec<Check> {
    let choose = move |drawing: &'static str, player: Player, random: f64, expected: &str| {
        let board = board_from(drawing);
        on_board(
            Check::new(format!("choose_move(&board, Player::{player:?}, {random:?})"), move || (rules.choose_move)(&board, player, random), expected, describe_choice(board, player)),
            drawing,
            None,
        )
    };
    vec![
        choose(CHOICES, Player::Green, 0.0, "a pit that gives another turn"),
        choose(CHOICES, Player::Green, 0.99, "a pit that gives another turn"),
        choose(CAPTURE_ONLY, Player::Green, 0.99, "a pit that captures"),
        choose(PURPLE_CHOICES, Player::Purple, 0.0, "a pit that gives another turn"),
        choose(NEITHER, Player::Green, 0.5, "a pit that does neither"),
        choose(GREEN_EMPTY, Player::Green, 0.5, "None"),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "pits_of",
            file: "step01_pits_of.rs",
            goal: "List the numbers of a player's six pits.",
            hint: "Start at the first pit: 0 for green, 7 for purple. let mut pits = Vec::new(); makes an empty Vec, for pit in first..first + 6 goes over that pit and the five after it, and pits.push(pit) adds each one.",
            try_it: "Point at a pit in the bottom row: it lights up, and a click picks up its stones. The stones don't go round yet: they all drop into the store on the right, even the computer's.",
            checks: pits_of,
        },
        Step {
            name: "store_of",
            file: "step02_store_of.rs",
            goal: "Find the number of a player's store.",
            hint: "player == Player::Green is true for green and false for purple. In Rust an if is an expression: if ... { 6 } else { 13 } is one of the two numbers, and it can be what the function returns.",
            try_it: "Each store now has its owner's color and symbol. The computer's stones go into its own store on the left, and the numbers at the top count each player's store.",
            checks: store_of,
        },
        Step {
            name: "next_pit",
            file: "step03_next_pit.rs",
            goal: "Find where the next stone goes, going round the board.",
            hint: "Start with let mut next = pit + 1;. The other player is if player == Player::Green { Player::Purple } else { Player::Green }, and store_of gives you their store. Then turn 14 into 0: next % 14 does that.",
            try_it: "Point at a pit: rings show where its stones will go, one pit for each stone, and the last ring has your color. Big pits go round the corner, and past the other store. Sowing still drops every stone in your store, though.",
            checks: next_pit,
        },
        Step {
            name: "sow",
            file: "step04_sow.rs",
            goal: "Drop the stones of a pit one at a time into the pits after it.",
            hint: "let stones = board[pit]; before you set the pit to 0. Then let mut last = pit; and a loop that runs once for every stone: for _ in 0..stones. Inside it, last = next_pit(last, player); and board[last] += 1;. Sowing { board, last } puts the two together.",
            try_it: "Pick a pit: its stones go round one at a time, and the hand shows how many are left. But then it's always the other player's turn, even when your last stone lands in your store.",
            checks: sow,
        },
        Step {
            name: "is_extra_turn",
            file: "step05_is_extra_turn.rs",
            goal: "Tell whether the last stone landed in the player's own store.",
            hint: "Compare last with store_of(player) using ==. That comparison is already true or false, so it can be what the function returns.",
            try_it: "Point at a pit whose last stone lands in your store: the store lights up. Sow it, and you go again. At the start, the third pit from the left does that.",
            checks: is_extra_turn,
        },
        Step {
            name: "opposite_pit",
            file: "step06_opposite_pit.rs",
            goal: "Find the pit across the board.",
            hint: "0 + 12, 1 + 11 and 5 + 7 are all the same. So you can get the pit across by taking pit away from that number.",
            try_it: "Point at a pit whose last stone lands in an empty pit of yours: the pit across lights up, because its stones could be yours. Sowing doesn't take them yet. That's the next step.",
            checks: opposite_pit,
        },
        Step {
            name: "capture",
            file: "step07_capture.rs",
            goal: "Take the stones across when the last stone lands in an empty pit of your own.",
            hint: "pits_of(player).contains(&last) tells you whether last is one of the player's pits. let mut board = board; lets you change the board: it's a copy, all yours.",
            try_it: "Land your last stone in an empty pit on your side: it and the stones across go into your store. The computer captures too, when it happens to.",
            checks: capture,
        },
        Step {
            name: "is_over",
            file: "step08_is_over.rs",
            goal: "Tell whether all the pits on one side are empty.",
            hint: "pits_of(Player::Green).iter().all(|&pit| board[pit] == 0) is true when all of green's pits are empty. Do the same for purple, and join the two with ||.",
            try_it: "Play until one side runs out of stones: the game ends. For now, the stones left in the pits stay there, and the game always calls it a draw.",
            checks: is_over,
        },
        Step {
            name: "sweep",
            file: "step09_sweep.rs",
            goal: "Put the stones left in each player's pits into their store.",
            hint: "let mut board = board;. Then for player in PLAYERS, and inside it for pit in pits_of(player): add board[pit] to board[store_of(player)], and set board[pit] to 0.",
            try_it: "When the game ends, the stones left on the board go into their owner's store, and the numbers at the top count them. It's still always a draw.",
            checks: sweep,
        },
        Step {
            name: "winner",
            file: "step10_winner.rs",
            goal: "Find the player with the bigger store, or None for a draw.",
            hint: "board[store_of(Player::Green)] is the number of stones in green's store. Compare the two stores with == and >, and return Some(Player::Green), Some(Player::Purple) or None.",
            try_it: "The game says who won when it ends. Can you beat the computer on Easy?",
            checks: winner,
        },
        Step {
            name: "choose_move",
            file: "step11_choose_move.rs",
            goal: "Make the computer go for another turn first, and then for a capture.",
            hint: "pits.iter().copied().filter(|&pit| ...).collect() keeps the pits for which your test is true, in a new Vec<usize>. For a capture: let sown = sow(*board, pit, player);, then compare capture(sown.board, sown.last, player)[store] with sown.board[store].",
            try_it: "On Medium, the computer takes every extra turn and every capture it can find now. Can you still beat it? Watch out for your empty pits across from its full ones.",
            checks: choose_move,
        },
    ]
}
