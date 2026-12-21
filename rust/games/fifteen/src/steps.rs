//! The steps of the 15 Puzzle, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::model::{Cell, Direction, Tiles};
use crate::puzzles::{draw, is_complete, is_solvable, puzzle_from};

const PUZZLE: &str = "the puzzle (. is the gap)";

fn size_of(tiles: &[u8]) -> usize {
    (tiles.len() as f64).sqrt().round() as usize
}

/// The places of a puzzle, numbered the way the Vec counts them.
fn indexes(size: usize) -> String {
    let width = (size * size - 1).to_string().len();
    (0..size)
        .map(|row| (0..size).map(|col| format!("{:>width$}", row * size + col)).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Context for a check: the Vec, and the puzzle it makes.
fn show_list(check: Check, tiles: &[u8]) -> Check {
    check.with_context("tiles", format!("{tiles:?}")).with_context(PUZZLE, draw(tiles, size_of(tiles)))
}

/// Context for a check: the puzzle, and the indexes of its places.
fn show_places(check: Check, tiles: &[u8]) -> Check {
    check.with_context(PUZZLE, draw(tiles, size_of(tiles))).with_context("the indexes", indexes(size_of(tiles)))
}

fn solved() -> Tiles {
    puzzle_from(
        "
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 14 15  .",
    )
}

fn solved_small() -> Tiles {
    puzzle_from(
        "
1 2 3
4 5 6
7 8 .",
    )
}

/// The gap is at index 5, in row 1 and column 1.
fn mixed() -> Tiles {
    puzzle_from(
        "
 5  1  3  4
 2  .  7  8
 9  6 10 12
13 14 11 15",
    )
}

/// The gap is at index 4, the start of row 1.
fn gap_left() -> Tiles {
    puzzle_from(
        "
 1  2  3  4
 .  5  6  7
 8  9 10 11
12 13 14 15",
    )
}

/// The gap is at index 9, in row 2 and column 1.
fn lines() -> Tiles {
    puzzle_from(
        "
 2  6  3  4
 1  5  7  8
 9  . 10 11
13 14 15 12",
    )
}

fn gap_first() -> Tiles {
    puzzle_from(
        "
 .  1  2  3
 4  5  6  7
 8  9 10 11
12 13 14 15",
    )
}

fn almost() -> Tiles {
    puzzle_from(
        "
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 15 14  .",
    )
}

/// Always the same series of numbers from 0 up to 1, so checks can repeat.
fn fixed_random() -> impl FnMut() -> f64 {
    let mut seed: u64 = 2024;
    move || {
        seed = seed * 16807 % 2147483647;
        (seed - 1) as f64 / 2147483646.0
    }
}

/// What one shuffle did to the solved puzzle.
fn describe_shuffle(result: &Tiles) -> String {
    let solved = solved();
    if result.len() != solved.len() {
        return format!("{result:?}");
    }
    if !is_complete(result) {
        return format!("tiles went missing or doubled:\n{}", draw(result, 4));
    }
    let changed: Vec<usize> = (0..result.len()).filter(|&index| result[index] != solved[index]).collect();
    match changed.as_slice() {
        [] => "the same puzzle, unchanged".to_owned(),
        [a, b] => {
            let steps = (a / 4).abs_diff(b / 4) + (a % 4).abs_diff(b % 4);
            if steps == 1 { "one tile slid into the gap".to_owned() } else { "one tile jumped into the gap from further away".to_owned() }
        }
        _ => format!("{} tiles moved:\n{}", changed.len() - 1, draw(result, 4)),
    }
}

const SHUFFLED_WELL: &str = "a puzzle that can be solved, with most tiles out of place";

fn describe_shuffled(result: &Tiles) -> String {
    if result.len() != 16 || !is_complete(result) {
        return describe_shuffle(result);
    }
    if !is_solvable(result, 4) {
        return format!("a puzzle that can’t be solved:\n{}", draw(result, 4));
    }
    let solved = solved();
    let out_of_place = (0..16).filter(|&index| result[index] != 0 && result[index] != solved[index]).count();
    if out_of_place >= 8 { SHUFFLED_WELL.to_owned() } else { format!("only {out_of_place} tiles out of place:\n{}", draw(result, 4)) }
}

fn describe_tiles(size: usize) -> impl Fn(&Tiles) -> String {
    move |tiles| draw(tiles, size)
}

fn cell_of(rules: Rules) -> Vec<Check> {
    [(0, 4, 0, 0), (6, 4, 1, 2), (3, 4, 0, 3), (15, 4, 3, 3), (5, 3, 1, 2)]
        .into_iter()
        .map(|(index, size, row, col)| {
            check(format!("cell_of({index}, {size})"), move || (rules.cell_of)(index, size), format!("{:?}", Cell { row, col }))
                .with_context(format!("the indexes of a {size} × {size} puzzle"), indexes(size))
        })
        .collect()
}

fn find_gap(rules: Rules) -> Vec<Check> {
    [(solved(), "the solved 15 Puzzle", 15), (mixed(), "the gap in row 1", 5), (solved_small(), "the solved 8 Puzzle", 8), (gap_first(), "the gap first", 0)]
        .into_iter()
        .map(|(tiles, note, expected)| {
            let shown = tiles.clone();
            show_list(check(format!("find_gap(&tiles), {note}"), move || (rules.find_gap)(&tiles), expected.to_string()), &shown)
        })
        .collect()
}

fn slide(rules: Rules) -> Vec<Check> {
    let middle = puzzle_from("1 2 3\n4 . 5\n6 7 8");
    let on = move |tiles: Tiles, index: usize, expected: &str| {
        let size = size_of(&tiles);
        let shown = tiles.clone();
        show_list(
            Check::new(format!("slide(tiles, {index})"), move || (rules.slide)(tiles.clone(), index), draw(&puzzle_from(expected), size), describe_tiles(size)),
            &shown,
        )
    };
    vec![
        on(solved(), 14, "1 2 3 4 5 6 7 8 9 10 11 12 13 14 . 15"),
        on(solved(), 11, "1 2 3 4 5 6 7 8 9 10 11 . 13 14 15 12"),
        on(middle, 1, "1 . 3 4 2 5 6 7 8"),
    ]
}

fn can_slide(rules: Rules) -> Vec<Check> {
    let on = move |tiles: Tiles, index: usize, note: &str, expected: bool| {
        let shown = tiles.clone();
        show_places(check(format!("can_slide(&tiles, {index}, 4), {note}"), move || (rules.can_slide)(&tiles, index, 4), expected.to_string()), &shown)
    };
    vec![
        on(mixed(), 1, "above the gap", true),
        on(mixed(), 6, "right of the gap", true),
        on(mixed(), 10, "diagonally below the gap", false),
        on(mixed(), 13, "two below the gap", false),
        on(gap_left(), 3, "at the end of the row above the gap", false),
    ]
}

fn format_time(rules: Rules) -> Vec<Check> {
    [(0, "0:00"), (9, "0:09"), (75, "1:15"), (600, "10:00")]
        .into_iter()
        .map(|(seconds, expected)| check(format!("format_time({seconds})"), move || (rules.format_time)(seconds), format!("{expected:?}")))
        .collect()
}

fn is_solved(rules: Rules) -> Vec<Check> {
    [(solved(), "the solved 15 Puzzle", true), (solved_small(), "the solved 8 Puzzle", true), (gap_first(), "the gap first", false), (almost(), "14 and 15 swapped", false)]
        .into_iter()
        .map(|(tiles, note, expected)| {
            let shown = tiles.clone();
            show_list(check(format!("is_solved(&tiles), {note}"), move || (rules.is_solved)(&tiles), expected.to_string()), &shown)
        })
        .collect()
}

fn shuffle(rules: Rules) -> Vec<Check> {
    let shown = solved();
    let twice = move || ((rules.shuffle)(solved(), 1, 4, &mut || 0.0), (rules.shuffle)(solved(), 1, 4, &mut || 0.99));
    let describe_twice = |(first, second): &(Tiles, Tiles)| {
        let what = describe_shuffle(second);
        if what != "one tile slid into the gap" {
            return what;
        }
        if first == second { format!("{what}, the same one as with || 0.0") } else { format!("{what}, another one than with || 0.0") }
    };
    vec![
        show_list(Check::new("shuffle(tiles, 0, 4, &mut || 0.5)", move || (rules.shuffle)(solved(), 0, 4, &mut || 0.5), draw(&solved(), 4), describe_tiles(4)), &shown),
        show_list(
            Check::new("shuffle(tiles, 1, 4, &mut || 0.0)", move || (rules.shuffle)(solved(), 1, 4, &mut || 0.0), "one tile slid into the gap", describe_shuffle),
            &shown,
        ),
        show_list(Check::new("shuffle(tiles, 1, 4, &mut || 0.99)", twice, "one tile slid into the gap, another one than with || 0.0", describe_twice), &shown),
        show_list(
            Check::new("shuffle(tiles, 200, 4, &mut random)", move || (rules.shuffle)(solved(), 200, 4, &mut fixed_random()), SHUFFLED_WELL, describe_shuffled),
            &shown,
        ),
    ]
}

fn tile_for_arrow(rules: Rules) -> Vec<Check> {
    let press = move |tiles: Tiles, name: &str, expected: Option<usize>| {
        let direction = match name {
            "left" => Direction { row: 0, col: -1 },
            "right" => Direction { row: 0, col: 1 },
            "up" => Direction { row: -1, col: 0 },
            _ => Direction { row: 1, col: 0 },
        };
        let size = size_of(&tiles);
        let shown = tiles.clone();
        show_places(
            check(
                format!("tile_for_arrow(&tiles, {direction:?}, {size}), the {name} arrow"),
                move || (rules.tile_for_arrow)(&tiles, direction, size),
                format!("{expected:?}"),
            ),
            &shown,
        )
    };
    vec![
        press(mixed(), "left", Some(6)),
        press(mixed(), "up", Some(9)),
        press(gap_left(), "right", None),
        press(puzzle_from("1 . 2\n3 4 5\n6 7 8"), "down", None),
        press(puzzle_from("1 2 .\n3 4 5\n6 7 8"), "left", None),
    ]
}

fn slide_line(rules: Rules) -> Vec<Check> {
    let click = move |index: usize, note: &str, expected: &str| {
        show_places(
            Check::new(format!("slide_line(tiles, {index}, 4), {note}"), move || (rules.slide_line)(lines(), index, 4), draw(&puzzle_from(expected), 4), describe_tiles(4)),
            &lines(),
        )
    };
    vec![
        click(11, "two right of the gap", "2 6 3 4 1 5 7 8 9 10 11 . 13 14 15 12"),
        click(1, "two above the gap", "2 . 3 4 1 6 7 8 9 5 10 11 13 14 15 12"),
        click(8, "next to the gap", "2 6 3 4 1 5 7 8 . 9 10 11 13 14 15 12"),
        click(0, "not in line with the gap", "2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12"),
        click(9, "the gap itself", "2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12"),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "cell_of",
            file: "step01_cell_of.rs",
            goal: "Work out the row and column of a place in the list.",
            hint: "index / size divides whole numbers and drops what's left over: that's the row. The % operator gives what is left over: 6 % 4 is 2, and that is the column. Both are a usize; as i32 turns them into the i32 that a Cell holds.",
            try_it: "The tiles sit in rows of four, and 3 × 3 gives rows of three. Tile 1 is still missing: that’s the next step.",
            checks: cell_of,
        },
        Step {
            name: "find_gap",
            file: "step02_find_gap.rs",
            goal: "Find the index of the gap.",
            hint: "for index in 0..tiles.len() goes over every index. Return index as soon as tiles[index] == 0. After the loop, return 0: Rust needs a value there, even though every puzzle has a gap.",
            try_it: "Tile 1 is back, and the gap is in the bottom right corner, where it belongs.",
            checks: find_gap,
        },
        Step {
            name: "slide",
            file: "step03_slide.rs",
            goal: "Swap a tile with the gap.",
            hint: "let mut tiles = tiles; lets you change them. Remember the gap's index with find_gap(&tiles), put the tile at index into the place of the gap, put a 0 where the tile was, and return tiles.",
            try_it: "Click any tile: it jumps into the gap, even from the other side of the board. Moves counts every one.",
            checks: slide,
        },
        Step {
            name: "can_slide",
            file: "step04_can_slide.rs",
            goal: "Let only the tiles right next to the gap slide.",
            hint: "Two places are next to each other when they are in the same row and their columns differ by 1, or in the same column and their rows differ by 1. (a - b).abs() is the difference between a and b, whichever is bigger.",
            try_it: "Only the tiles next to the gap can move now. Move the mouse over them: they light up.",
            checks: can_slide,
        },
        Step {
            name: "format_time",
            file: "step05_format_time.rs",
            goal: "Show the time in minutes and seconds.",
            hint: "seconds / 60 is the minutes, and seconds % 60 the seconds left over. In format!, {:02} writes a number with at least two digits, with a 0 in front if needed.",
            try_it: "Make a move and watch Time: it counts 0:58, 0:59, 1:00.",
            checks: format_time,
        },
        Step {
            name: "is_solved",
            file: "step06_is_solved.rs",
            goal: "Find out whether the tiles are in order.",
            hint: "for index in 0..tiles.len() - 1 goes over every index except the last one. Return false as soon as tiles[index] as usize isn’t index + 1. After the loop, return true. Why doesn’t the gap need a check of its own?",
            try_it: "Slide a tile out of place and back again: the puzzle notices that it’s solved, and the timer stops.",
            checks: is_solved,
        },
        Step {
            name: "shuffle",
            file: "step07_shuffle.rs",
            goal: "Mix up the puzzle with random slides.",
            hint: "Inside the repeat loop, start with let mut choices = Vec::new(); and push every index for which can_slide(&result, index, size) is true. Then (random() * choices.len() as f64) as usize is a random place in choices.",
            try_it: "New game shuffles the tiles: now it’s a real puzzle. Try the 8 Puzzle first. Your fewest moves show up as Best.",
            checks: shuffle,
        },
        Step {
            name: "tile_for_arrow",
            file: "step08_tile_for_arrow.rs",
            goal: "Find the tile that an arrow key slides into the gap.",
            hint: "Get the gap’s row and column with cell_of(find_gap(tiles), size), and subtract direction.row and direction.col. If both are from 0 to size - 1 (use size as i32 to compare), turn them back into an index: Some((row * size + col) as usize).",
            try_it: "Play with the arrow keys: each one slides a tile that way.",
            checks: tile_for_arrow,
        },
        Step {
            name: "slide_line",
            file: "step09_slide_line.rs",
            goal: "Slide every tile between the clicked one and the gap.",
            hint: "One of gap.row - tile.row and gap.col - tile.col is 0, so (gap.row - tile.row).abs() + (gap.col - tile.col).abs() is the number of tiles that move. In a for loop, if let Some(next) = tile_for_arrow(&result, direction, size) { result = slide(result, next); }",
            try_it: "Click a tile further along the gap’s row or column: the whole line slides at once.",
            checks: slide_line,
        },
    ]
}
