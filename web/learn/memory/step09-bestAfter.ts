/**
 * Step 9: remember the best game
 *
 * When you win, the game asks this function for the new best score. `best` is
 * the fewest turns a game at this size was won in so far, or `null` if none
 * was won yet. `turns` is how many turns this game took.
 *
 * Return the new best score: the smaller of the two numbers, or `turns` if
 * `best` is `null`.
 *
 *     bestAfter(null, 20)   --->   20    the first win is the best so far
 *     bestAfter(15, 20)     --->   15
 *     bestAfter(15, 12)     --->   12    a new best!
 *
 * Right now it returns `best`, so the best score never changes.
 */
export function bestAfter(best: number | null, turns: number): number | null {
  // TODO: replace this line.
  return best
}
