//! The steps of Towers, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{describe_moves, draw_pegs, pegs_in_code};
use crate::model::{Move, Pegs};

const SIDE: &str = "the pegs, from the side";

fn pegs(discs: [&[u32]; 3]) -> Pegs {
    discs.iter().map(|peg| peg.to_vec()).collect()
}

fn start_pegs(rules: Rules) -> Vec<Check> {
    vec![
        check("start_pegs(3)", move || (rules.start_pegs)(3), "[[3, 2, 1], [], []]"),
        check("start_pegs(5)", move || (rules.start_pegs)(5), "[[5, 4, 3, 2, 1], [], []]"),
        check("start_pegs(1)", move || (rules.start_pegs)(1), "[[1], [], []]"),
    ]
}

fn top_disc(rules: Rules) -> Vec<Check> {
    vec![
        check("top_disc(&[3, 2, 1])", move || (rules.top_disc)(&[3, 2, 1]), "1"),
        check("top_disc(&[5, 4])", move || (rules.top_disc)(&[5, 4]), "4"),
        check("top_disc(&[2])", move || (rules.top_disc)(&[2]), "2"),
        check("top_disc(&[])", move || (rules.top_disc)(&[]), "0"),
    ]
}

fn move_disc(rules: Rules) -> Vec<Check> {
    let move_on = |before: Pegs, from: usize, to: usize, expected: &str| {
        let call = format!("move_disc({}, {from}, {to})", pegs_in_code(&before));
        let side = draw_pegs(&before);
        check(call, move || (rules.move_disc)(before.clone(), from, to), expected).with_context(SIDE, side)
    };
    vec![
        move_on(pegs([&[3, 2, 1], &[], &[]]), 0, 2, "[[3, 2], [], [1]]"),
        move_on(pegs([&[3, 2], &[], &[1]]), 0, 1, "[[3], [2], [1]]"),
        move_on(pegs([&[3], &[2], &[1]]), 2, 1, "[[3], [2, 1], []]"),
    ]
}

fn can_move(rules: Rules) -> Vec<Check> {
    let can = |before: Pegs, from: usize, to: usize, expected: bool| {
        let call = format!("can_move(&{}, {from}, {to})", pegs_in_code(&before));
        let side = draw_pegs(&before);
        check(call, move || (rules.can_move)(&before, from, to), expected.to_string()).with_context(SIDE, side)
    };
    vec![
        can(pegs([&[3, 2, 1], &[], &[]]), 0, 2, true),
        can(pegs([&[3, 2], &[], &[1]]), 0, 2, false),
        can(pegs([&[3, 2], &[], &[1]]), 2, 0, true),
        can(pegs([&[3, 2], &[], &[1]]), 1, 0, false),
    ]
}

fn is_solved(rules: Rules) -> Vec<Check> {
    let solved = |before: Pegs, size: u32, expected: bool| {
        let call = format!("is_solved(&{}, {size})", pegs_in_code(&before));
        let side = draw_pegs(&before);
        check(call, move || (rules.is_solved)(&before, size), expected.to_string()).with_context(SIDE, side)
    };
    vec![
        solved(pegs([&[3, 2, 1], &[], &[]]), 3, false),
        solved(pegs([&[], &[], &[3, 2, 1]]), 3, true),
        solved(pegs([&[], &[3, 2, 1], &[]]), 3, false),
        solved(pegs([&[3], &[], &[2, 1]]), 3, false),
        solved(pegs([&[], &[], &[4, 3, 2, 1]]), 4, true),
    ]
}

fn fewest_moves(rules: Rules) -> Vec<Check> {
    [(1, 1), (2, 3), (3, 7), (7, 127)]
        .into_iter()
        .map(|(size, moves)| check(format!("fewest_moves({size})"), move || (rules.fewest_moves)(size), moves.to_string()))
        .collect()
}

fn spare_of(rules: Rules) -> Vec<Check> {
    [(0, 2, 1), (0, 1, 2), (2, 0, 1), (1, 2, 0)]
        .into_iter()
        .map(|(from, to, spare)| check(format!("spare_of({from}, {to})"), move || (rules.spare_of)(from, to), spare.to_string()))
        .collect()
}

fn solve(rules: Rules) -> Vec<Check> {
    let plan = |size: u32, from: usize, to: usize, expected: &[(usize, usize)]| {
        let expected: Vec<Move> = expected.iter().map(|&(from, to)| Move { from, to }).collect();
        let start: Pegs = (0..3).map(|peg| if peg == from { (1..=size).rev().collect() } else { Vec::new() }).collect();
        Check::new(format!("solve({size}, {from}, {to})"), move || (rules.solve)(size, from, to), describe_moves(&expected), |moves| {
            describe_moves(moves)
        })
        .with_context(SIDE, draw_pegs(&start))
    };
    vec![
        plan(1, 0, 2, &[(0, 2)]),
        plan(2, 0, 1, &[(0, 2), (0, 1), (2, 1)]),
        plan(3, 0, 2, &[(0, 2), (0, 1), (2, 1), (0, 2), (1, 0), (1, 2), (0, 2)]),
        plan(2, 2, 0, &[(2, 1), (2, 0), (1, 0)]),
        plan(0, 0, 2, &[]),
    ]
}

fn rating(rules: Rules) -> Vec<Check> {
    [(7, 3, "Perfect!"), (10, 3, "Very good"), (14, 3, "Good"), (15, 3, "Solved"), (31, 5, "Perfect!")]
        .into_iter()
        .map(|(moves, size, expected)| check(format!("rating({moves}, {size})"), move || (rules.rating)(moves, size), format!("{expected:?}")))
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "start_pegs",
            file: "step01_start_pegs.rs",
            goal: "Stack all the discs on the left peg, the largest at the bottom.",
            hint: "Start with let mut tower = Vec::new();, and a for loop over (1..=size).rev(), which counts down from size to 1, that puts each disc on with tower.push(disc). Then give back vec![tower, vec![], vec![]].",
            try_it: "The whole tower stands on the left peg. Pick 3 to 7 discs under the board. Now click the left peg: the wrong disc comes up! That's next.",
            checks: start_pegs,
        },
        Step {
            name: "top_disc",
            file: "step02_top_disc.rs",
            goal: "Find the disc on top of a peg.",
            hint: "peg.last() is Some(&disc) for the last disc, or None for an empty peg, and a match can deal with both. Or check peg.is_empty() first, then use peg[peg.len() - 1].",
            try_it: "Click the left peg, or press 1: the top disc comes up. Click it again to put it down. It can't go on another peg yet.",
            checks: top_disc,
        },
        Step {
            name: "move_disc",
            file: "step03_move_disc.rs",
            goal: "Move the top disc of one peg onto another.",
            hint: "let mut pegs = pegs; lets you change the pegs. pegs[from].pop() takes the top disc off peg from and gives Some(disc), or None if there was none, so if let Some(disc) = pegs[from].pop() { ... } gets the disc, and pegs[to].push(disc) puts it on top of peg to.",
            try_it: "Lift a disc and click another peg, or drag it there: it moves! Keys 1, 2 and 3 work too. But any disc can go anywhere, even on a smaller one. That's next.",
            checks: move_disc,
        },
        Step {
            name: "can_move",
            file: "step04_can_move.rs",
            goal: "Decide whether a disc may go on a peg.",
            hint: "Start with let disc = top_disc(&pegs[from]); and let below = top_disc(&pegs[to]);. Then go down the list in the file with an if for each point.",
            try_it: "Lift a disc: an arrow points at each peg it may go to, and a cross marks each peg it may not go to. Now get the whole tower onto the right peg.",
            checks: can_move,
        },
        Step {
            name: "is_solved",
            file: "step05_is_solved.rs",
            goal: "Find out whether the whole tower is on the right peg.",
            hint: "The right peg is pegs[2]. It holds every disc when its len() is size. len() is a usize and size a u32, so compare pegs[2].len() == size as usize. A comparison is already true or false, so you can give it back as it is.",
            try_it: "Get the whole tower onto the right peg: the game ends, and Best keeps your fewest moves for each number of discs.",
            checks: is_solved,
        },
        Step {
            name: "fewest_moves",
            file: "step06_fewest_moves.rs",
            goal: "Work out the fewest moves that take a tower across.",
            hint: "2u32.pow(size) is 2 multiplied by itself size times. Then take away 1.",
            try_it: "Fewest at the top shows the real minimum now: 7 moves for 3 discs, and 127 for 7. Can you move 3 discs in 7?",
            checks: fewest_moves,
        },
        Step {
            name: "spare_of",
            file: "step07_spare_of.rs",
            goal: "Find the third peg: the one that is neither from nor to.",
            hint: "Loop over 0..3 and return the peg that is neither from nor to. Or take a shortcut: 0 + 1 + 2 is 3.",
            try_it: "Press Watch: the solver takes the two smallest discs over to the right peg, by way of the spare peg in the middle. Then it stops: that's all it knows so far.",
            checks: spare_of,
        },
        Step {
            name: "solve",
            file: "step08_solve.rs",
            goal: "List every move that takes a tower from one peg to another.",
            hint: "let mut moves = solve(size - 1, from, spare); starts the list, moves.push(Move { from, to }) adds the largest disc's move, and moves.extend(after) adds the rest. \"attempt to subtract with overflow\" means solve got to size 0 and still took 1 away: check point 1. A stack overflow means it never stops calling itself: check that each call has size - 1.",
            try_it: "Press Watch and see your solver move the whole tower, in the fewest moves there can be. Try it with 7 discs: 127 moves!",
            checks: solve,
        },
        Step {
            name: "rating",
            file: "step09_rating.rs",
            goal: "Rate a finished game.",
            hint: "Start with let fewest = fewest_moves(size);. Then a row of if statements, each with its own return, from the best rating down. For one and a half times, compare moves * 2 <= fewest * 3. The last line gives what's left over.",
            try_it: "Finish a game, or let Watch finish one: the panel rates it now. Perfect! takes the fewest moves there can be.",
            checks: rating,
        },
    ]
}
