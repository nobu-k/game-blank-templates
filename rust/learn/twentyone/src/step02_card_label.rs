//! Step 2: label the cards
//!
//! The corners of each card show what this function returns. Right now that is
//! the rank, so an ace says 1, and a jack, a queen and a king say 11, 12 and 13.
//!
//! Return the text for the corners of card:
//!
//! ```text
//! rank    1      2 to 10        11     12     13
//! label   "A"    "2" to "10"    "J"    "Q"    "K"
//! ```
//!
//! The function returns a String, so turn each label into one: "A".to_string(),
//! and for the number cards card.rank.to_string(), which makes "7" from 7.

use twentyone::model::Card;

pub fn card_label(card: Card) -> String {
    // TODO: give aces, jacks, queens and kings their letters.
    card.rank.to_string()
}
