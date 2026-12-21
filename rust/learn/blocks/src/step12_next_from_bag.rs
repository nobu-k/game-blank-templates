//! Step 12: shuffle the shapes
//!
//! Which shape comes next? Picking any shape at random can bring the same one
//! three times in a row, or keep the long I away for ages. So the game uses a
//! bag: all seven shapes go in, they come out one at a time in random order,
//! and once the bag is empty, all seven go back in. That way every shape comes
//! once in every seven pieces.
//!
//! `bag` lists the shapes still in the bag. Return the shape to play next and
//! the bag without it, as a Draw such as
//! `Draw { shape: Shape::T, bag: vec![Shape::S, Shape::Z] }`.
//!
//! Right now this always takes the first shape, so the pieces come in the same
//! order every time: I, O, T, S, Z, J, L, and again. Take a random one
//! instead. `random` is a number that is at least 0 and always less than 1,
//! so `(random * shapes.len() as f64) as usize` is a random position in the
//! list. `bag` is a slice you can only read, so make the new bag as a new Vec.

use blocks::model::{Draw, SHAPES, Shape};

pub fn next_from_bag(bag: &[Shape], random: f64) -> Draw {
    // An empty bag gets all seven shapes again.
    let shapes: &[Shape] = if bag.is_empty() { &SHAPES } else { bag };
    // TODO: take a random shape instead of the first.
    Draw {
        shape: shapes[0],
        bag: shapes[1..].to_vec(),
    }
}
