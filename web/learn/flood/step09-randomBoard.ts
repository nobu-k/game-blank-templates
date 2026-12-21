/**
 * Step 9: deal a new board
 *
 * Right now every game starts with the same board of diagonal stripes. Make
 * a random one instead: `size` rows of `size` squares, each with a random
 * color from 0 up to, but not including, `colors`.
 *
 * Call `random()` to get a random number. It works just like
 * `Math.random()`: the number is at least 0 and always less than 1, such as
 * 0.7316. Multiply it by `colors` and round down with `Math.floor`.
 *
 * Fill the board row by row from the top, and each row from left to right,
 * so the checks get the same board as you.
 */
import type { Board } from '../../src/games/flood/types.ts'

export function randomBoard(
  size: number,
  colors: number,
  random: () => number = Math.random,
): Board {
  // TODO: replace all of this.
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) =>
      Math.floor((col + row) / 2) % colors,
    ),
  )
}
