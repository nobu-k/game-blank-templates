//! Step 1: roll the dice
//!
//! Each turn you roll five dice up to three times. This function gets the
//! dice as they are, such as [2, 3, 4, 5, 6], and for each die whether you
//! keep it, such as [true, false, true, false, false].
//!
//! Return new dice in the same order. A die you keep shows the same face.
//! Every other die gets a random face from 1 to 6:
//!
//! ```text
//! dice      [2,    3,     4,    5,     6    ]
//! kept      [true, false, true, false, false]
//! result    [2,    ?,     4,    ?,     ?    ]
//! ```
//!
//! Right now the dice come back as they were: they tumble, then land on five
//! 1s every time.
//!
//! Call random() to get a random number: it is at least 0.0 and always less
//! than 1.0, such as 0.7316. Call it once for each die you roll. It's an f64;
//! (random() * 6.0) as u32 turns a number from 0.0 to 5.99 into 0 to 5.

pub fn roll_dice(dice: &[u32], kept: &[bool], random: &mut dyn FnMut() -> f64) -> Vec<u32> {
    // TODO: roll the dice that aren't kept.
    dice.to_vec()
}
