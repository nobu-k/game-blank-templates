//! Step 1: keys for the pads
//!
//! The four pads are numbered from 0 to 3, starting at the top left. Each one
//! has a number key and an arrow key:
//!
//! ```text
//! pad 0          pad 1
//! key 1 or ↑     key 2 or →
//!
//! pad 2          pad 3
//! key 3 or ←     key 4 or ↓
//! ```
//!
//! When a key goes down, the game asks this function which pad it presses.
//! `key` is the key as egui names it: `Key::Num1`, `Key::Num2`, `Key::Num3`
//! and `Key::Num4` for the number keys, and `Key::ArrowUp`, `Key::ArrowRight`,
//! `Key::ArrowLeft` and `Key::ArrowDown` for the arrows.
//!
//! Return the number of the pad that `key` presses, as `Some(0)` for pad 0,
//! or `None` for any other key: `None` means "no pad".
//!
//! Right now no key presses a pad, so you can only click them. Try that
//! first: each pad lights up. (The web and Python versions also play a note
//! for each pad. This one is silent.)

use echo::model::{Key, Pad};

pub fn pad_for_key(key: Key) -> Option<Pad> {
    // TODO: replace this line.
    None
}
