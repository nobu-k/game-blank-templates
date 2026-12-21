//! Step 5: add up a hand, with aces
//!
//! This adds up the cards with your card_value, so an ace always counts 1:
//! an ace and a 7 make 8. But an ace may also count 11, whichever is better
//! for the hand: as close to 21 as possible, without going over.
//!
//! Only one ace can ever count 11, because two of them would make 22. So:
//!
//!   1. Add up the cards with card_value, as the code below does. Aces count 1.
//!   2. Find out whether the hand has an ace: a card with rank 1.
//!   3. If it has one, and the total plus 10 is 21 or less, add 10. That ace
//!      now counts 11.
//!   4. Return the total.
//!
//! ```text
//! A 7        8, and 8 + 10 is 18           →  18
//! A 7 9      17, but 17 + 10 would be 27   →  17
//! A A 9      11, and 11 + 10 is 21         →  21
//! ```

use twentyone::model::Card;

use crate::step04_card_value::card_value;

pub fn hand_value(cards: &[Card]) -> u32 {
    let mut total = 0;
    for card in cards {
        total += card_value(*card);
    }
    // TODO: let one ace count 11 when that doesn't take the total over 21.
    total
}
