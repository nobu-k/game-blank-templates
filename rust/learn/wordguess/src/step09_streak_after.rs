//! Step 9: count your wins in a row
//!
//! At the top of the screen, Streak is how many words you found in a row, and
//! Best is the longest streak so far. When a game ends, the game calls this
//! function with the streak so far, and whether you won.
//!
//! `streak` holds two numbers, such as `Streak { current: 2, best: 5 }`.
//! Return a new one:
//!
//! - `current`: one more after a win, and back to 0 after a loss.
//! - `best`: the old best, or the new `current` if that's bigger.
//!
//! ```text
//! streak_after(Streak { current: 2, best: 5 }, true)    --->   Streak { current: 3, best: 5 }
//! streak_after(Streak { current: 5, best: 5 }, true)    --->   Streak { current: 6, best: 6 }
//! streak_after(Streak { current: 3, best: 5 }, false)   --->   Streak { current: 0, best: 5 }
//! ```
//!
//! Right now this gives back `streak` as it is, so both stay at 0.
//!
//! `streak.current` is the number in `current`. `a.max(b)` gives the
//! bigger of two numbers. `Streak { current: 1, best: 4 }` makes a new
//! Streak.

use wordguess::model::Streak;

pub fn streak_after(streak: Streak, won: bool) -> Streak {
    // TODO: replace this line.
    streak
}
