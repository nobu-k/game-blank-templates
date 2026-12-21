//! The steps of Dots and Boxes, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{boxes_beside, count_sides, describe_game, draw, draw_lines, draw_owners, game_from, has_line, owners_from};
use crate::geometry::on_board;
use crate::model::{Box, Dir, GameState, Line, Player, Point};

const FRESH: &str = "
·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·
";

// Boxes with 3, 2 and 4 sides at the top; 1, 1 and 2 in the middle; 2, 0
// and 2 at the bottom.
const COUNTING: &str = "
·───·───·───·
│       │ B │
·───·   ·───·
        │
·   ·   ·   ·
│           │
·───·   ·───·
";

// The middle line down completes both top boxes, the bottom left line the
// bottom left box.
const CLOSING: &str = "
·───·───·
│       │
·───·───·
│   │
·   ·   ·
";

const SCATTERED: &str = "
·───·   ·
│
·   ·───·

·   ·   ·
";

const CORNER: &str = "
·───·   ·
│
·   ·   ·

·   ·───·
";

const THREE_SIDES: &str = "
·───·   ·
│
·───·   ·

·   ·   ·
";

const TWO_SIDES: &str = "
·───·
│
·   ·
";

const EMPTY_ONE: &str = "
·   ·

·   ·
";

const ONE_BOX: &str = "
·───·
│   │
·───·
";

const FULL: &str = "
·───·───·
│ B │ R │
·───·───·
│ B │ B │
·───·───·
";

const LAST_LINE: &str = "
·───·───·
│ B │ R │
·───·───·
│ B │   │
·───·   ·
";

const FULL_THREE: &str = "
·───·───·───·
│ R │ R │ B │
·───·───·───·
│ B │ R │ B │
·───·───·───·
│ R │ R │ B │
·───·───·───·
";

const OFFER: &str = "
·───·   ·
│   │
·   ·   ·

·   ·   ·
";

const TWO_OFFERS: &str = "
·───·   ·───·
│   │   │   │
·   ·   ·   ·

·   ·   ·   ·

·   ·   ·   ·
";

fn across(col: i32, row: i32) -> Line {
    Line { dir: Dir::Across, col, row }
}

fn down(col: i32, row: i32) -> Line {
    Line { dir: Dir::Down, col, row }
}

fn blue(drawing: &str) -> GameState {
    game_from(drawing, Player::Blue)
}

/// A line as a learner would write it, such as "Line { dir: Dir::Across, col: 1, row: 0 }".
fn code(line: Line) -> String {
    format!("Line {{ dir: Dir::{:?}, col: {}, row: {} }}", line.dir, line.col, line.row)
}

/// Shows the board a check is about.
fn on_board_of(check: Check, game: &GameState) -> Check {
    check.with_context("board", draw(game, None, None))
}

/// Shows the board a check is about, with its line marked.
fn with_line(check: Check, game: &GameState, line: Line) -> Check {
    check.with_context("board (the line is drawn double)", draw(game, Some(line), None))
}

/// Sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_boxes(boxes: &Vec<Box>) -> String {
    let mut boxes = boxes.clone();
    boxes.sort_by_key(|b| (b.col, b.row));
    format!("{boxes:?}")
}

/// What kind of line the computer picked, since more than one may be right.
fn describe_choice(game: GameState) -> impl Fn(&Option<Line>) -> String {
    move |line| {
        let Some(line) = *line else { return "None".into() };
        if !on_board(line, game.size) {
            return format!("{line:?}, which is not on the board");
        }
        if has_line(&game.lines, line) {
            return format!("{line:?}, which is drawn already");
        }
        let sides: Vec<usize> = boxes_beside(line, game.size).into_iter().map(|b| count_sides(&game.lines, b)).collect();
        if sides.contains(&3) {
            "a line that takes a box".into()
        } else if sides.contains(&2) {
            "a line that draws the third side of a box".into()
        } else {
            "a safe line".into()
        }
    }
}

fn nearest_line(rules: Rules) -> Vec<Check> {
    [(0.5, 0.1, across(0, 0)), (1.5, 1.3, across(1, 1)), (0.9, 1.5, down(1, 1)), (2.95, 2.4, down(3, 2)), (0.2, 0.3, down(0, 0))]
        .into_iter()
        .map(|(x, y, expected)| check(format!("nearest_line(Point {{ x: {x:?}, y: {y:?} }})"), move || (rules.nearest_line)(Point { x, y }), format!("{expected:?}")))
        .collect()
}

fn all_lines(rules: Rules) -> Vec<Check> {
    [ONE_BOX, FULL, FULL_THREE]
        .into_iter()
        .map(|drawing| {
            let game = blue(drawing);
            let size = game.size;
            Check::new(format!("all_lines({size})"), move || (rules.all_lines)(size), draw_lines(&game.lines, size), move |lines: &Vec<Line>| draw_lines(lines, size))
        })
        .collect()
}

fn is_drawn(rules: Rules) -> Vec<Check> {
    let is = move |line: Line, expected: bool| {
        on_board_of(check(format!("is_drawn(&lines, {})", code(line)), move || (rules.is_drawn)(&blue(SCATTERED).lines, line), expected.to_string()), &blue(SCATTERED))
    };
    vec![
        is(across(0, 0), true),
        is(across(1, 1), true),
        is(down(1, 1), false),
        is(across(0, 1), false),
        check(format!("is_drawn(&[], {})", code(down(0, 0))), move || (rules.is_drawn)(&[], down(0, 0)), "false"),
    ]
}

fn sides_drawn(rules: Rules) -> Vec<Check> {
    let count = move |b: Box, expected: usize| {
        check(format!("sides_drawn(&lines, {b:?})"), move || (rules.sides_drawn)(&blue(COUNTING).lines, b), expected.to_string())
            .with_context("board (the box is marked ?)", draw(&blue(COUNTING), None, Some(b)))
    };
    vec![
        count(Box { col: 0, row: 0 }, 3),
        count(Box { col: 2, row: 0 }, 4),
        count(Box { col: 2, row: 1 }, 2),
        count(Box { col: 0, row: 1 }, 1),
        count(Box { col: 1, row: 2 }, 0),
    ]
}

fn boxes_of(rules: Rules) -> Vec<Check> {
    let find = move |line: Line, expected: Vec<Box>| {
        with_line(Check::new(format!("boxes_of({}, 3)", code(line)), move || (rules.boxes_of)(line, 3), describe_boxes(&expected), describe_boxes), &blue(FRESH), line)
    };
    vec![
        find(across(1, 1), vec![Box { col: 1, row: 0 }, Box { col: 1, row: 1 }]),
        find(down(1, 2), vec![Box { col: 0, row: 2 }, Box { col: 1, row: 2 }]),
        find(across(2, 0), vec![Box { col: 2, row: 0 }]),
        find(down(3, 1), vec![Box { col: 2, row: 1 }]),
        find(across(0, 3), vec![Box { col: 0, row: 2 }]),
    ]
}

fn completed_by(rules: Rules) -> Vec<Check> {
    let find = move |line: Line, expected: Vec<Box>| {
        with_line(
            Check::new(
                format!("completed_by(&lines, {}, 2)", code(line)),
                move || (rules.completed_by)(&blue(CLOSING).lines, line, 2),
                describe_boxes(&expected),
                describe_boxes,
            ),
            &blue(CLOSING),
            line,
        )
    };
    vec![
        find(down(1, 0), vec![Box { col: 0, row: 0 }, Box { col: 1, row: 0 }]),
        find(across(0, 2), vec![Box { col: 0, row: 1 }]),
        find(down(2, 1), vec![]),
        find(across(1, 2), vec![]),
    ]
}

fn draw_line(rules: Rules) -> Vec<Check> {
    let after = move |drawing: &'static str, turn: Player, line: Line, expected: &str, expected_turn: Player| {
        let game = game_from(drawing, turn);
        with_line(
            Check::new(
                format!("draw_line(state, {})", code(line)),
                move || (rules.draw_line)(game_from(drawing, turn), line),
                describe_game(&game_from(expected, expected_turn)),
                describe_game,
            ),
            &game,
            line,
        )
        .with_context("whose turn", format!("{turn:?}"))
    };
    vec![
        after(CLOSING, Player::Blue, down(2, 1), "·───·───·\n│       │\n·───·───·\n│   │   │\n·   ·   ·", Player::Red),
        after(CLOSING, Player::Blue, down(1, 0), "·───·───·\n│ B │ B │\n·───·───·\n│   │\n·   ·   ·", Player::Blue),
        after(CLOSING, Player::Red, across(0, 2), "·───·───·\n│       │\n·───·───·\n│ R │\n·───·   ·", Player::Red),
        after(
            COUNTING,
            Player::Red,
            down(1, 0),
            "·───·───·───·\n│ R │   │ B │\n·───·   ·───·\n        │\n·   ·   ·   ·\n│           │\n·───·   ·───·",
            Player::Red,
        ),
    ]
}

fn scores(rules: Rules) -> Vec<Check> {
    [("B R . / B . . / . . R", 2, 2), ("B B / R B", 3, 1), ("R R R R / B R . B / R B B . / . R B R", 5, 8), (". . . / . . . / . . .", 0, 0)]
        .into_iter()
        .map(|(drawing, blue, red)| {
            check("scores(&owners)", move || (rules.scores)(&owners_from(drawing)), format!("Scores {{ blue: {blue}, red: {red} }}"))
                .with_context("owners (B is blue, R is red)", draw_owners(&owners_from(drawing)))
        })
        .collect()
}

fn is_over(rules: Rules) -> Vec<Check> {
    [(FULL, true), (LAST_LINE, false), (FULL_THREE, true), (FRESH, false)]
        .into_iter()
        .map(|(drawing, expected)| on_board_of(check("is_over(&state)", move || (rules.is_over)(&blue(drawing)), expected.to_string()), &blue(drawing)))
        .collect()
}

fn safe_lines(rules: Rules) -> Vec<Check> {
    let find = move |drawing: &'static str, expected: &str| {
        let game = blue(drawing);
        let size = game.size;
        on_board_of(
            Check::new(
                format!("safe_lines(&lines, {size})"),
                move || (rules.safe_lines)(&blue(drawing).lines, size),
                draw_lines(&blue(expected).lines, size),
                move |lines: &Vec<Line>| draw_lines(lines, size),
            ),
            &game,
        )
    };
    vec![
        find(CORNER, "·   ·───·\n        │\n·   ·───·\n│   │   │\n·───·   ·"),
        find(THREE_SIDES, "·   ·───·\n        │\n·   ·───·\n│   │   │\n·───·───·"),
        find(EMPTY_ONE, ONE_BOX),
        find(TWO_SIDES, EMPTY_ONE),
    ]
}

fn choose_line(rules: Rules) -> Vec<Check> {
    let choose = move |drawing: &'static str, turn: Player, random: f64, expected: &str| {
        let game = game_from(drawing, turn);
        on_board_of(
            Check::new(format!("choose_line(&state, {random:?})"), move || (rules.choose_line)(&game_from(drawing, turn), random), expected, describe_choice(game.clone())),
            &game,
        )
    };
    let take = |random: f64| {
        on_board_of(
            check(format!("choose_line(&state, {random:?})"), move || (rules.choose_line)(&game_from(OFFER, Player::Red), random), format!("{:?}", Some(across(0, 1)))),
            &game_from(OFFER, Player::Red),
        )
    };
    vec![
        take(0.0),
        take(0.99),
        choose(TWO_OFFERS, Player::Red, 0.5, "a line that takes a box"),
        choose(CORNER, Player::Blue, 0.5, "a safe line"),
        choose(TWO_SIDES, Player::Blue, 0.5, "a line that draws the third side of a box"),
        choose(FULL, Player::Blue, 0.0, "None"),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "nearest_line",
            file: "step01_nearest_line.rs",
            goal: "Find the line closest to the pointer.",
            hint: "1.7_f64.floor() is 1.0, 1.7_f64.round() is 2.0, and (-0.3_f64).abs() is 0.3. as i32 turns 2.0 into 2, and f64::from(row) turns a row back into a number with a point. Make both lines first, then compare how far away they are with <=.",
            try_it: "Point at the board: the line closest to the pointer lights up, and a click draws it. The computer can’t find a line to answer with yet, so choose 2 players and draw for both.",
            checks: nearest_line,
        },
        Step {
            name: "all_lines",
            file: "step02_all_lines.rs",
            goal: "List every line of a board.",
            hint: "One pair of loops for the lines across: for row in 0..=size goes over every row of dots, and a loop inside it over the columns. Then another pair for the lines down. Mind .. and ..=: 0..size stops before size, 0..=size at size.",
            try_it: "Faint guides show where each line can go, and with 1 player the computer answers each of your lines. Sometimes it seems to skip its turn: it drew a line that was there already. You can do that too.",
            checks: all_lines,
        },
        Step {
            name: "is_drawn",
            file: "step03_is_drawn.rs",
            goal: "Find out whether a line is drawn already.",
            hint: "lines.contains(&line) is true when one of the lines equals line. Or loop with for &drawn in lines and compare each with ==.",
            try_it: "A line can only be drawn once now. Lines that are there don’t light up when you point at them, and the computer always draws a new one.",
            checks: is_drawn,
        },
        Step {
            name: "sides_drawn",
            file: "step04_sides_drawn.rs",
            goal: "Count how many sides of a box are drawn.",
            hint: "let Box { col, row } = b; gives the box's parts names. Put the four sides in an array, [a, b, c, d], then count the ones for which is_drawn(lines, side) is true: with a counter in a for loop, or with .into_iter().filter(...).count().",
            try_it: "Draw three sides of a box: it lights up, because whoever draws the fourth side gets it. Nobody can take boxes yet, though.",
            checks: sides_drawn,
        },
        Step {
            name: "boxes_of",
            file: "step05_boxes_of.rs",
            goal: "Find the one or two boxes next to a line.",
            hint: "Make the two boxes with a match on line.dir, or an if line.dir == Dir::Across. Then push each one into a Vec if its col and row are both 0 or more, and less than size.",
            try_it: "Point at a line: the boxes on both sides of it show your mark faintly, as if the line would take them. That isn’t right for most lines yet. The next step fixes it.",
            checks: boxes_of,
        },
        Step {
            name: "completed_by",
            file: "step06_completed_by.rs",
            goal: "Find the boxes that a line completes.",
            hint: "boxes_of(line, size).into_iter().filter(|&b| ...).collect() keeps the boxes for which your test is true. The test is whether sides_drawn(lines, b) is 3.",
            try_it: "Now your faint mark only shows when the line you point at completes a box. Draw that line: the box stays empty for now.",
            checks: completed_by,
        },
        Step {
            name: "draw_line",
            file: "step07_draw_line.rs",
            goal: "Draw a line, give its player the boxes it completes, and pass the turn on if there are none.",
            hint: "Call completed_by before the line goes into state.lines. for b in &boxes runs your code for each box, and boxes.is_empty() tells you whether the player draws again. state.owners[b.row as usize][b.col as usize] = Some(state.turn) gives a box away.",
            try_it: "Complete a box: it gets your color and mark, and you draw again. The computer takes boxes too, when it happens to complete one.",
            checks: draw_line,
        },
        Step {
            name: "scores",
            file: "step08_scores.rs",
            goal: "Count the boxes of each player.",
            hint: "Start with let mut scores = Scores { blue: 0, red: 0 };. Then for row in owners and for owner in row go over every box, and if *owner == Some(Player::Blue), scores.blue += 1. The same for red.",
            try_it: "The numbers at the top count everyone’s boxes as you play.",
            checks: scores,
        },
        Step {
            name: "is_over",
            file: "step09_is_over.rs",
            goal: "Tell whether every line is drawn.",
            hint: "Compare how many lines are drawn, state.lines.len(), with how many lines the board has: all_lines(state.size).len().",
            try_it: "Draw the last line: the game ends and says who won. Then play again!",
            checks: is_over,
        },
        Step {
            name: "safe_lines",
            file: "step10_safe_lines.rs",
            goal: "List the free lines that don’t draw the third side of a box.",
            hint: "Go over all_lines(size) and push the lines that pass both tests into a new Vec. For the boxes, boxes_of(line, size).into_iter().all(|b| sides_drawn(lines, b) < 2) is true when the test is true for every box next to the line.",
            try_it: "On Medium, the computer stops drawing third sides, so it no longer hands you boxes. But it ignores the boxes you leave open, too.",
            checks: safe_lines,
        },
        Step {
            name: "choose_line",
            file: "step11_choose_line.rs",
            goal: "Make the computer take every box it can.",
            hint: "free.iter().copied().filter(|&line| !completed_by(lines, line, size).is_empty()).collect() gives the lines that take a box, as a Vec<Line>. Then pick from that Vec if it isn’t empty, else from safe, else from free.",
            try_it: "Medium takes every box you leave open now, and plays safe otherwise. Can you still beat it? Near the end, when every line gives something away, give away as few boxes as you can.",
            checks: choose_line,
        },
    ]
}
