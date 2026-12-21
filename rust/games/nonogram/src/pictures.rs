//! The hand-made puzzles. Each has one solution that line logic alone finds.

use crate::grids::grid_from;
use crate::model::{Picture, PictureColor};

/// A picture as text, the way grids::grid_from reads it.
pub struct Drawn {
    pub name: &'static str,
    pub color: PictureColor,
    pub drawing: &'static str,
}

pub const SMALL: [Drawn; 6] = [
    Drawn {
        name: "a heart",
        color: PictureColor::Red,
        drawing: "
            . # . # .
            # # # # #
            # # # # #
            . # # # .
            . . # . .
        ",
    },
    Drawn {
        name: "a house",
        color: PictureColor::Yellow,
        drawing: "
            . . # . .
            . # # # .
            # # # # #
            . # . # .
            . # . # .
        ",
    },
    Drawn {
        name: "a tree",
        color: PictureColor::Green,
        drawing: "
            . . # . .
            . # # # .
            # # # # #
            . . # . .
            . . # . .
        ",
    },
    Drawn {
        name: "a bell",
        color: PictureColor::Yellow,
        drawing: "
            . . # . .
            . # # # .
            . # # # .
            # # # # #
            . . # . .
        ",
    },
    Drawn {
        name: "a sailboat",
        color: PictureColor::Blue,
        drawing: "
            . . # . .
            . . # # .
            . . # . .
            # # # # #
            . # # # .
        ",
    },
    Drawn {
        name: "a cat",
        color: PictureColor::Purple,
        drawing: "
            # . . . #
            # # . # #
            # # # # #
            # . # . #
            . # # # .
        ",
    },
];

pub const LARGE: [Drawn; 6] = [
    Drawn {
        name: "a cat",
        color: PictureColor::Purple,
        drawing: "
            . # . . . . . . # .
            . # # . . . . # # .
            . # # # # # # # # .
            # # # # # # # # # #
            # # . # # # # . # #
            # # # # # # # # # #
            # # # . # # . # # #
            . # # # . . # # # .
            . . # # # # # # . .
            . . . # # # # . . .
        ",
    },
    Drawn {
        name: "a sailboat",
        color: PictureColor::Blue,
        drawing: "
            . . . . # . . . . .
            . . . . # # . . . .
            . . . . # # # . . .
            . . . . # # # # . .
            . . . . # # # # # .
            . . . . # . . . . .
            # # # # # # # # # #
            . # # # # # # # # .
            . . # # # # # # . .
            # . # # . # # . # #
        ",
    },
    Drawn {
        name: "a mushroom",
        color: PictureColor::Red,
        drawing: "
            . . . # # # # . . .
            . # # # # # # # # .
            # # . . # # . . # #
            # # # # # # # # # #
            # . # # . . # # . #
            . # # # # # # # # .
            . . . # . . # . . .
            . . . # . . # . . .
            . . . # . . # . . .
            . . . # # # # . . .
        ",
    },
    Drawn {
        name: "a pine tree",
        color: PictureColor::Green,
        drawing: "
            . . . . # # . . . .
            . . . # # # # . . .
            . . # # # # # # . .
            . . . . # # . . . .
            . . # # # # # # . .
            . # # # # # # # # .
            . . . # # # # . . .
            . # # # # # # # # .
            # # # # # # # # # #
            . . . . # # . . . .
        ",
    },
    Drawn {
        name: "an umbrella",
        color: PictureColor::Purple,
        drawing: "
            . . . . # # . . . .
            . . # # # # # # . .
            . # # # # # # # # .
            # # # # # # # # # #
            # . # . # # . # . #
            . . . . # # . . . .
            . . . . # # . . . .
            . . . . # # . . . .
            . # # . # # . . . .
            . . # # # . . . . .
        ",
    },
    Drawn {
        name: "a fish",
        color: PictureColor::Yellow,
        drawing: "
            . . . . . . . . . .
            . . . . # # # # . .
            # . . # # # # # # .
            # # . # # # . # # #
            . # # # # # # # # #
            . # # # # # # # # #
            # # . # # # # # # #
            # . . # # # # # # .
            . . . . # # # # . .
            . . . . . . . . . .
        ",
    },
];

/// The pictures of a size: 5 × 5 or 10 × 10.
pub fn pictures(size: usize) -> &'static [Drawn] {
    if size == 10 { &LARGE } else { &SMALL }
}

/// Picture number of the size.
pub fn picture(size: usize, number: usize) -> Picture {
    let drawn = &pictures(size)[number];
    Picture { name: drawn.name, color: drawn.color, grid: grid_from(drawn.drawing) }
}
