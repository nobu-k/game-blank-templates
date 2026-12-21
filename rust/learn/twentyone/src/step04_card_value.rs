//! Step 4: count a card
//!
//! The totals beside the hands add up what this function returns. Right now it
//! returns the rank, so a king counts 13, and a queen with a king makes 25.
//!
//! Return the points card is worth:
//!
//! ```text
//! ace          1    (it may count 11 instead: that's the next step)
//! 2 to 10      the number on the card
//! J, Q and K   10
//! ```

use twentyone::model::Card;

pub fn card_value(card: Card) -> u32 {
    // TODO: jacks, queens and kings count 10.
    card.rank
}
