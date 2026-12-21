/**
 * Step 9: make up a picture
 *
 * The hand-made pictures run out. Random puzzles never do: the game makes up
 * a picture of random squares, works out its clues with your functions, and
 * hides it for you to find.
 *
 * Return a grid of `size` rows, each a list of `size` marks. Make it row by
 * row from the top, and each row from left to right, the way you read. For
 * each square, call `random()` once: if it gives a number less than
 * FILL_CHANCE (that's 0.6), the square is 'filled', and if not, it's 'empty'.
 *
 * `random()` works like `Math.random()`: it gives a number that is at least 0
 * and less than 1, such as 0.7316. So about 6 squares in 10 are filled.
 *
 * Right now every square is filled, so a Random puzzle is a full square.
 */
import { FILL_CHANCE } from '../../src/games/nonogram/types.ts'
import type { Grid } from '../../src/games/nonogram/types.ts'

export function randomPicture(
  size: number,
  random: () => number = Math.random,
): Grid {
  // TODO: replace this line.
  return Array.from({ length: size }, () => Array(size).fill('filled'))
}
