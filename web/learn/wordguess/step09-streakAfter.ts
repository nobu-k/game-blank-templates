/**
 * Step 9: count your wins in a row
 *
 * At the top of the page, Streak is how many words you found in a row, and
 * Best is the longest streak so far. When a game ends, the game calls this
 * function with the streak so far, and whether you won.
 *
 * `streak` is an object with two numbers, such as { current: 2, best: 5 }.
 * Return a new one:
 *
 *   - `current`: one more after a win, and back to 0 after a loss.
 *   - `best`: the old best, or the new `current` if that's bigger.
 *
 *     streakAfter({ current: 2, best: 5 }, true)    --->   { current: 3, best: 5 }
 *     streakAfter({ current: 5, best: 5 }, true)    --->   { current: 6, best: 6 }
 *     streakAfter({ current: 3, best: 5 }, false)   --->   { current: 0, best: 5 }
 *
 * Right now this returns `streak` as it is, so both stay at 0.
 *
 * `streak.current` is the number in `current`. `Math.max(a, b)` gives the
 * bigger of two numbers. Make a new object, such as `{ current: 1, best: 4 }`,
 * instead of changing `streak`.
 */
import type { Streak } from '../../src/games/wordguess/types.ts'

export function streakAfter(streak: Streak, won: boolean): Streak {
  // TODO: replace this line.
  return streak
}
