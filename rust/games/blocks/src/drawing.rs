//! Wells and pieces as text, for tests and for the learner's checks.

use crate::model::{COLS, Cell, Draw, Piece, ROWS, SHAPES, Shape, Square, Well};

fn shape_of(mark: &str) -> Square {
    SHAPES
        .into_iter()
        .find(|shape| format!("{shape:?}") == mark)
}

/// A well from a picture of its bottom rows, one line per row, with a shape's
/// letter for a block and . for an empty square. The rows above are empty:
///
/// ```text
/// well_from("
///     . . . . . . . . . .
///     L L L . . . . . I I
/// ")
/// ```
pub fn well_from(picture: &str) -> Well {
    let lines: Well = picture
        .trim()
        .lines()
        .map(|line| line.split_whitespace().map(shape_of).collect())
        .collect();
    let mut well = vec![vec![None; COLS as usize]; (ROWS as usize).saturating_sub(lines.len())];
    well.extend(lines);
    well
}

/// The cells of the well a piece is on. The same as `cells_of` in game.rs.
pub fn cells_in(piece: Piece) -> Vec<Cell> {
    piece
        .blocks
        .iter()
        .map(|block| Cell {
            col: piece.col + block.col,
            row: piece.row + block.row,
        })
        .collect()
}

/// A shape's letter, such as T.
pub fn letter(shape: Shape) -> String {
    format!("{shape:?}")
}

/// Draws the bottom of the well, from the row above the highest block, with
/// numbered columns and rows. Letters are blocks, . is empty, and # marks
/// cells (such as a piece's).
pub fn draw_well(well: &Well, cells: &[Cell]) -> String {
    let is_marked = |col: usize, row: usize| {
        cells
            .iter()
            .any(|cell| cell.col == col as i32 && cell.row == row as i32)
    };
    let is_used = |index: usize| {
        well[index].iter().any(Option::is_some) || cells.iter().any(|cell| cell.row == index as i32)
    };
    let from = match (0..well.len()).find(|&index| is_used(index)) {
        Some(first) => first.saturating_sub(1),
        None => well.len().saturating_sub(3),
    };

    let numbers: String = (0..COLS).map(|col| format!(" {col}")).collect();
    let mut lines = vec![format!("col   {numbers}")];
    if from > 0 {
        lines.push(format!("(rows 0 to {} are empty)", from - 1));
    }
    for (index, row) in well.iter().enumerate().skip(from) {
        let marks: String = row
            .iter()
            .enumerate()
            .map(|(col, square)| {
                let mark = if is_marked(col, index) {
                    "#".to_owned()
                } else {
                    square.map_or(".".to_owned(), letter)
                };
                format!(" {mark}")
            })
            .collect();
        let note = if row.len() == COLS as usize {
            String::new()
        } else {
            format!("  ({} squares, not {COLS})", row.len())
        };
        lines.push(format!("row {index:>2} {marks}{note}"));
    }
    if well.len() != ROWS as usize {
        lines.push(format!("({} rows, not {ROWS})", well.len()));
    }
    lines.join("\n")
}

/// One cell per line, sorted, because their order doesn't matter.
pub fn describe_cells(cells: &[Cell]) -> String {
    if cells.is_empty() {
        return "an empty Vec".to_owned();
    }
    let mut sorted = cells.to_vec();
    sorted.sort_by_key(|cell| (cell.row, cell.col));
    sorted
        .iter()
        .map(|cell| format!("{cell:?}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A piece's blocks drawn in its box, # for a block.
pub fn draw_box(piece: Piece) -> String {
    let size = piece.shape.box_size();
    let is_in_box = piece
        .blocks
        .iter()
        .all(|block| (0..size).contains(&block.col) && (0..size).contains(&block.row));
    if !is_in_box {
        return format!("blocks outside the box:\n{}", describe_cells(&piece.blocks));
    }
    (0..size)
        .map(|row| {
            (0..size)
                .map(|col| {
                    if piece.blocks.contains(&Cell { col, row }) {
                        "#"
                    } else {
                        "."
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A piece: its shape, where its box is, and its blocks drawn in the box.
pub fn describe_piece(piece: Piece) -> String {
    format!(
        "{:?} piece at col: {}, row: {}\n{}",
        piece.shape,
        piece.col,
        piece.row,
        draw_box(piece)
    )
}

/// What wall_kick gives back: Some piece, or None.
pub fn describe_kick(piece: Option<Piece>) -> String {
    match piece {
        Some(piece) => format!(
            "Some({:?} piece at col: {}, row: {})\n{}",
            piece.shape,
            piece.col,
            piece.row,
            draw_box(piece)
        ),
        None => "None".to_owned(),
    }
}

/// The bag in the order of SHAPES, because the order doesn't matter.
pub fn describe_bag(bag: &[Shape]) -> String {
    let mut sorted = bag.to_vec();
    sorted.sort();
    format!("{sorted:?}")
}

pub fn describe_draw(draw: &Draw) -> String {
    format!(
        "Draw {{ shape: {:?}, bag: {} }}",
        draw.shape,
        describe_bag(&draw.bag)
    )
}
