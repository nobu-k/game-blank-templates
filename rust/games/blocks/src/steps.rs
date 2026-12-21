//! The steps of Falling Blocks, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{
    cells_in, describe_cells, describe_draw, describe_kick, describe_piece, draw_well, well_from,
};
use crate::model::{COLS, Cell, Draw, Piece, ROWS, Shape, Well};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// A piece of shape with its box at col and row.
fn piece_at(shape: Shape, col: i32, row: i32) -> Piece {
    Piece {
        shape,
        blocks: shape.blocks(),
        col,
        row,
    }
}

fn turned(shape: Shape, col: i32, row: i32, blocks: [Cell; 4]) -> Piece {
    Piece {
        shape,
        blocks,
        col,
        row,
    }
}

// Turned blocks, written out so the checks don't depend on rotate.
const T_RIGHT: [Cell; 4] = [
    Cell { col: 1, row: 0 },
    Cell { col: 1, row: 1 },
    Cell { col: 2, row: 1 },
    Cell { col: 1, row: 2 },
];
const T_DOWN: [Cell; 4] = [
    Cell { col: 0, row: 1 },
    Cell { col: 1, row: 1 },
    Cell { col: 2, row: 1 },
    Cell { col: 1, row: 2 },
];
const I_UP: [Cell; 4] = [
    Cell { col: 2, row: 0 },
    Cell { col: 2, row: 1 },
    Cell { col: 2, row: 2 },
    Cell { col: 2, row: 3 },
];
const L_LEFT: [Cell; 4] = [
    Cell { col: 0, row: 0 },
    Cell { col: 1, row: 0 },
    Cell { col: 1, row: 1 },
    Cell { col: 1, row: 2 },
];

fn empty() -> Well {
    well_from(". . . . . . . . . .")
}

fn pile() -> Well {
    well_from(
        "
        . . . . O O . . . .
        J J J . O O . L L L
        ",
    )
}

/// Two full rows, 17 and 19.
fn two_full() -> Well {
    well_from(
        "
        . . . . . . . . . .
        L L L I I I I T T T
        L Z Z . O O J J J T
        S S T T T O O J Z Z
        ",
    )
}

/// A shaft one column wide, with no room to turn.
fn shaft() -> Well {
    well_from(&["J J J J . J J J J J"; 6].join("\n"))
}

/// A check about a piece shows the piece, and the well with it in.
fn about(check: Check, piece: Piece, well: Option<&Well>) -> Check {
    let check = check.with_context("piece", describe_piece(piece));
    match well {
        Some(well) => {
            check.with_context("well (# is the piece)", draw_well(well, &cells_in(piece)))
        }
        None => check,
    }
}

fn describe_well(well: &Well) -> String {
    draw_well(well, &[])
}

fn move_piece(rules: Rules) -> Vec<Check> {
    let t = piece_at(Shape::T, 3, 0);
    [
        (0, 1, piece_at(Shape::T, 3, 1)),
        (-1, 0, piece_at(Shape::T, 2, 0)),
        (2, 5, piece_at(Shape::T, 5, 5)),
    ]
    .into_iter()
    .map(|(dx, dy, expected)| {
        about(
            Check::new(
                format!("move_piece(piece, {dx}, {dy})"),
                move || (rules.move_piece)(t, dx, dy),
                describe_piece(expected),
                |piece| describe_piece(*piece),
            ),
            t,
            None,
        )
    })
    .collect()
}

fn cells_of(rules: Rules) -> Vec<Check> {
    let cells = move |piece: Piece, expected: Vec<Cell>, where_: &str| {
        about(
            Check::new(
                format!("cells_of(piece), where piece is {where_}"),
                move || (rules.cells_of)(piece),
                describe_cells(&expected),
                |cells| describe_cells(cells),
            ),
            piece,
            None,
        )
    };
    vec![
        cells(
            piece_at(Shape::T, 0, 0),
            vec![cell(1, 0), cell(0, 1), cell(1, 1), cell(2, 1)],
            "a T in the top left corner",
        ),
        cells(
            piece_at(Shape::T, 3, 5),
            vec![cell(4, 5), cell(3, 6), cell(4, 6), cell(5, 6)],
            "a T with its box at col 3, row 5",
        ),
        cells(
            piece_at(Shape::I, 3, 0),
            vec![cell(3, 1), cell(4, 1), cell(5, 1), cell(6, 1)],
            "an I at the top",
        ),
        cells(
            turned(Shape::L, 6, 10, L_LEFT),
            vec![cell(6, 10), cell(7, 10), cell(7, 11), cell(7, 12)],
            "an L that has been turned",
        ),
    ]
}

fn fits(rules: Rules) -> Vec<Check> {
    let middle = cells_in(piece_at(Shape::T, 3, 5));
    let corners = [
        cell(0, 0),
        cell(COLS - 1, 0),
        cell(0, ROWS - 1),
        cell(COLS - 1, ROWS - 1),
    ];
    let outside = [cell(-1, 5), cell(COLS, 5), cell(5, ROWS), cell(5, -1)];
    let on_block = cells_in(piece_at(Shape::T, 3, 17));
    let on_top = cells_in(piece_at(Shape::T, 3, 16));
    let names = |cells: &[Cell]| {
        cells
            .iter()
            .map(|cell| format!("{cell:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // The cells, and the well with them marked.
    let show = |check: Check, well: &Well, cells: &[Cell]| {
        check
            .with_context("cells", describe_cells(cells))
            .with_context("well (# marks the cells)", draw_well(well, cells))
    };
    vec![
        show(
            check(
                "fits(&well, &cells), where the well is empty and the cells are in the middle",
                {
                    let middle = middle.clone();
                    move || (rules.fits)(&empty(), &middle)
                },
                "true",
            ),
            &empty(),
            &middle,
        ),
        check(
            format!(
                "fits(&well, &[cell]) for each corner of the empty well: {}",
                names(&corners)
            ),
            move || corners.map(|corner| (rules.fits)(&empty(), &[corner])),
            "[true, true, true, true]",
        ),
        check(
            format!(
                "fits(&well, &[cell]) for a cell just outside each side of the empty well: {}",
                names(&outside)
            ),
            move || outside.map(|cell| (rules.fits)(&empty(), &[cell])),
            "[false, false, false, false]",
        ),
        show(
            check(
                "fits(&well, &cells), where one of the cells has a block on it",
                {
                    let on_block = on_block.clone();
                    move || (rules.fits)(&pile(), &on_block)
                },
                "false",
            ),
            &pile(),
            &on_block,
        ),
        show(
            check(
                "fits(&well, &cells), where the cells are right on top of the blocks",
                {
                    let on_top = on_top.clone();
                    move || (rules.fits)(&pile(), &on_top)
                },
                "true",
            ),
            &pile(),
            &on_top,
        ),
    ]
}

fn lock_piece(rules: Rules) -> Vec<Check> {
    let bottom = piece_at(Shape::T, 3, 18);
    let on_pile = piece_at(Shape::T, 3, 16);
    vec![
        about(
            Check::new(
                "lock_piece(well, piece), where the well is empty",
                move || (rules.lock_piece)(empty(), bottom),
                describe_well(&well_from(
                    "
                    . . . . T . . . . .
                    . . . T T T . . . .
                    ",
                )),
                describe_well,
            ),
            bottom,
            Some(&empty()),
        ),
        about(
            Check::new(
                "lock_piece(well, piece), where the piece lies on other blocks",
                move || (rules.lock_piece)(pile(), on_pile),
                describe_well(&well_from(
                    "
                    . . . . T . . . . .
                    . . . T T T . . . .
                    . . . . O O . . . .
                    J J J . O O . L L L
                    ",
                )),
                describe_well,
            ),
            on_pile,
            Some(&pile()),
        ),
    ]
}

fn drop_distance(rules: Rules) -> Vec<Check> {
    let drop = move |piece: Piece, well: fn() -> Well, expected: i32, where_: &str| {
        about(
            check(
                format!("drop_distance(&well, piece), where {where_}"),
                move || (rules.drop_distance)(&well(), piece),
                expected.to_string(),
            ),
            piece,
            Some(&well()),
        )
    };
    vec![
        drop(piece_at(Shape::T, 3, 0), empty, 18, "the well is empty"),
        drop(
            piece_at(Shape::T, 3, 0),
            pile,
            16,
            "the piece is above an O",
        ),
        drop(piece_at(Shape::O, 0, 0), pile, 17, "the piece is above a J"),
        drop(
            piece_at(Shape::T, 3, 16),
            pile,
            0,
            "the piece has landed already",
        ),
    ]
}

fn rotate(rules: Rules) -> Vec<Check> {
    let t = piece_at(Shape::T, 3, 5);
    let i = piece_at(Shape::I, 3, 0);
    let describe = |piece: &Piece| describe_piece(*piece);
    vec![
        about(
            Check::new(
                "rotate(piece), where piece is a T",
                move || (rules.rotate)(t),
                describe_piece(turned(Shape::T, 3, 5, T_RIGHT)),
                describe,
            ),
            t,
            None,
        ),
        about(
            Check::new(
                "rotate(rotate(piece)), where piece is a T",
                move || (rules.rotate)((rules.rotate)(t)),
                describe_piece(turned(Shape::T, 3, 5, T_DOWN)),
                describe,
            ),
            t,
            None,
        ),
        about(
            Check::new(
                "rotate(piece), where piece is an I",
                move || (rules.rotate)(i),
                describe_piece(turned(Shape::I, 3, 0, I_UP)),
                describe,
            ),
            i,
            None,
        ),
    ]
}

fn wall_kick(rules: Rules) -> Vec<Check> {
    let kick = move |piece: Piece, well: fn() -> Well, expected: Option<Piece>, where_: &str| {
        about(
            Check::new(
                format!("wall_kick(&well, piece), where {where_}"),
                move || (rules.wall_kick)(&well(), piece),
                describe_kick(expected),
                |kicked| describe_kick(*kicked),
            ),
            piece,
            Some(&well()),
        )
    };
    vec![
        kick(
            turned(Shape::T, 3, 5, T_RIGHT),
            empty,
            Some(turned(Shape::T, 3, 5, T_RIGHT)),
            "the piece fits where it is",
        ),
        kick(
            turned(Shape::T, -1, 10, T_DOWN),
            empty,
            Some(turned(Shape::T, 0, 10, T_DOWN)),
            "the piece pokes out on the left",
        ),
        kick(
            turned(Shape::T, 8, 10, T_DOWN),
            empty,
            Some(turned(Shape::T, 7, 10, T_DOWN)),
            "the piece pokes out on the right",
        ),
        kick(
            piece_at(Shape::I, -2, 10),
            empty,
            Some(piece_at(Shape::I, 0, 10)),
            "an I pokes out 2 columns on the left",
        ),
        kick(
            piece_at(Shape::I, 2, 15),
            shaft,
            None,
            "an I in a narrow shaft can't lie down",
        ),
    ]
}

fn full_rows(rules: Rules) -> Vec<Check> {
    fn bottom_full() -> Well {
        well_from(
            "
            . . . . . . . . . .
            Z Z L L L O O I I I
            ",
        )
    }
    fn top_full() -> Well {
        let mut well = empty();
        well[0] = vec![Some(Shape::I); COLS as usize];
        well
    }
    let rows = move |well: fn() -> Well, expected: &str, where_: &str| {
        check(
            format!("full_rows(&well), where {where_}"),
            move || (rules.full_rows)(&well()),
            expected,
        )
        .with_context("well", describe_well(&well()))
    };
    vec![
        rows(empty, "[]", "the well is empty"),
        rows(bottom_full, "[19]", "the bottom row is full"),
        rows(two_full, "[17, 19]", "two rows are full"),
        rows(top_full, "[0]", "the top row is full"),
    ]
}

fn clear_rows(rules: Rules) -> Vec<Check> {
    fn bottom_full() -> Well {
        well_from(
            "
            . . . . . . . . . .
            . . . J . . . . . .
            Z Z L L L O O I I I
            ",
        )
    }
    vec![
        Check::new(
            "clear_rows(well, &[19])",
            move || (rules.clear_rows)(bottom_full(), &[19]),
            describe_well(&well_from(". . . J . . . . . .")),
            describe_well,
        )
        .with_context("well", describe_well(&bottom_full())),
        Check::new(
            "clear_rows(well, &[17, 19])",
            move || (rules.clear_rows)(two_full(), &[17, 19]),
            describe_well(&well_from("L Z Z . O O J J J T")),
            describe_well,
        )
        .with_context("well", describe_well(&two_full())),
        Check::new(
            "clear_rows(well, &[])",
            move || (rules.clear_rows)(pile(), &[]),
            describe_well(&pile()),
            describe_well,
        )
        .with_context("well", describe_well(&pile())),
    ]
}

fn score_for(rules: Rules) -> Vec<Check> {
    [
        (1, 1, 100),
        (2, 1, 400),
        (4, 1, 1600),
        (3, 5, 4500),
        (0, 3, 0),
    ]
    .into_iter()
    .map(|(lines, level, points)| {
        check(
            format!("score_for({lines}, {level})"),
            move || (rules.score_for)(lines, level),
            points.to_string(),
        )
    })
    .collect()
}

fn speed_for(rules: Rules) -> Vec<Check> {
    [
        (1, "1.0"),
        (2, "1.5"),
        (5, "3.0"),
        (19, "10.0"),
        (30, "10.0"),
    ]
    .into_iter()
    .map(|(level, speed)| {
        check(
            format!("speed_for({level})"),
            move || (rules.speed_for)(level),
            speed,
        )
    })
    .collect()
}

fn next_from_bag(rules: Rules) -> Vec<Check> {
    use Shape::{I, J, L, O, S, T, Z};
    let draw = move |bag: Vec<Shape>, random: f64, expected: Draw| {
        let shapes = bag
            .iter()
            .map(|shape| format!("Shape::{shape:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        Check::new(
            format!("next_from_bag(&[{shapes}], {random:?})"),
            move || (rules.next_from_bag)(&bag, random),
            describe_draw(&expected),
            describe_draw,
        )
    };
    vec![
        draw(
            vec![T, S, Z],
            0.0,
            Draw {
                shape: T,
                bag: vec![S, Z],
            },
        ),
        draw(
            vec![T, S, Z],
            0.5,
            Draw {
                shape: S,
                bag: vec![T, Z],
            },
        ),
        draw(
            vec![T, S, Z],
            0.99,
            Draw {
                shape: Z,
                bag: vec![T, S],
            },
        ),
        draw(
            vec![],
            0.5,
            Draw {
                shape: S,
                bag: vec![I, O, T, Z, J, L],
            },
        ),
    ]
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "move_piece",
            file: "step01_move_piece.rs",
            goal: "Move a piece some columns to the side and some rows down.",
            hint: "Piece { col: piece.col + dx, ..piece } makes a new Piece with a new col, and everything else from piece. Do the same for row and dy.",
            try_it: "Press an arrow key: a square falls down the well, and Left and Right move it. It slides out through the walls, and it vanishes when it lands. Those come next.",
            checks: move_piece,
        },
        Step {
            name: "cells_of",
            file: "step02_cells_of.rs",
            goal: "Find the four cells of the well that a piece is on.",
            hint: "piece.blocks.iter().map(|block| Cell { col: piece.col + block.col, row: ... }).collect() makes a Vec with one cell for each block. Or push them onto a Vec in a for loop.",
            try_it: "Play a few pieces: they have their shapes now, and the Next box shows the one that comes after. They still slide through the walls.",
            checks: cells_of,
        },
        Step {
            name: "fits",
            file: "step03_fits.rs",
            goal: "Find out whether every cell is inside the well and empty.",
            hint: "A for loop over cells can return false as soon as one cell is off the well or taken, and return true after the loop. Check the walls first: cell.col < 0 || cell.col >= COLS || ... and only then read well[cell.row as usize][cell.col as usize].is_some().",
            try_it: "Move a piece against a wall: it stops there. Pieces still vanish when they land.",
            checks: fits,
        },
        Step {
            name: "lock_piece",
            file: "step04_lock_piece.rs",
            goal: "Put a piece's blocks into the well, marked with its shape.",
            hint: "Write mut before well in the first line, so you may change it. for cell in cells_of(piece) { ... } goes through the cells: set well[cell.row as usize][cell.col as usize] to Some(piece.shape), and give well back after the loop.",
            try_it: "Pieces land and pile up. Let the pile grow to the top: when a new piece doesn't fit, the game is over. Full rows stay for now.",
            checks: lock_piece,
        },
        Step {
            name: "drop_distance",
            file: "step05_drop_distance.rs",
            goal: "Count how many rows a piece can fall before it lands.",
            hint: "let mut distance = 0; then while distance < ROWS && fits(well, &cells_of(move_piece(piece, 0, distance + 1))) { distance += 1; }. Each time round, it tries one row further.",
            try_it: "An outline under the piece shows where it will land, and Space drops it there at once.",
            checks: drop_distance,
        },
        Step {
            name: "rotate",
            file: "step06_rotate.rs",
            goal: "Turn a piece a quarter turn clockwise in its box.",
            hint: "let size = piece.shape.box_size(); Then piece.blocks.map(|block| Cell { col: ..., row: ... }) is an array with every block moved, with the formula from the comment. Piece { blocks: ..., ..piece } is the new piece.",
            try_it: "Press Up or X: the piece turns. Right next to a wall it may not turn yet, if it would poke out.",
            checks: rotate,
        },
        Step {
            name: "wall_kick",
            file: "step07_wall_kick.rs",
            goal: "Find a place for a turned piece: where it is, or 1 or 2 columns to the side.",
            hint: "for dx in [0, -1, 1, -2, 2] { let moved = move_piece(piece, dx, 0); ... }. Inside the loop, return Some(moved) if fits(well, &cells_of(moved)) is true.",
            try_it: "Move a piece against a wall and turn it: it slides over to make room. Even a long I standing against the wall can lie down.",
            checks: wall_kick,
        },
        Step {
            name: "full_rows",
            file: "step08_full_rows.rs",
            goal: "Find the rows that have no empty square.",
            hint: "for (index, row) in well.iter().enumerate() { ... } goes through the rows with their numbers. row.iter().all(|square| square.is_some()) is true if no square in the row is empty. Push the index of each full row onto a Vec.",
            try_it: "Fill a whole row: it flashes, and Lines goes up by one. It doesn't go away yet.",
            checks: full_rows,
        },
        Step {
            name: "clear_rows",
            file: "step09_clear_rows.rs",
            goal: "Take rows out of the well, and add as many empty rows on top.",
            hint: "for (index, row) in well.into_iter().enumerate() { if !rows.contains(&index) { kept.push(row); } } keeps the rows that stay. Then a for loop can push vec![None; COLS as usize] onto a Vec of empty rows, once for every row that went, and extend(kept) adds the rest.",
            try_it: "Fill a row: it flashes and goes, and everything above it moves down. Try clearing two or more at once!",
            checks: clear_rows,
        },
        Step {
            name: "score_for",
            file: "step10_score_for.rs",
            goal: "Score points for rows cleared at once, at a level.",
            hint: "lines * lines is the number of rows times itself. Multiply that by 100 and by level.",
            try_it: "Clear rows and watch the Score. Two rows at once are worth four times as much as one!",
            checks: score_for,
        },
        Step {
            name: "speed_for",
            file: "step11_speed_for.rs",
            goal: "Make pieces fall faster at higher levels.",
            hint: "level as f64 turns the level into an f64, so (level as f64 - 1.0) / 2.0 is how much faster than at level 1. a.min(b) gives the smaller of two numbers, so speed.min(10.0) is never more than 10.",
            try_it: "Clear ten rows: you reach Level 2, and the pieces fall faster. How far can you get?",
            checks: speed_for,
        },
        Step {
            name: "next_from_bag",
            file: "step12_next_from_bag.rs",
            goal: "Pick a random shape from the bag, and take it out.",
            hint: "let index = (random * shapes.len() as f64) as usize; is a random position. let mut rest = shapes.to_vec(); makes a Vec you may change, and rest.remove(index) takes the shape at that position out of it and gives it to you.",
            try_it: "The pieces come in a new order every time, and every seven pieces bring each shape once. Have a good game!",
            checks: next_from_bag,
        },
    ]
}
