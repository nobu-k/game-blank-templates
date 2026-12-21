/**
 * Step 7: shuffle the tiles
 *
 * New game takes the solved puzzle and shuffles it with this function. Right
 * now it returns the tiles as they are, so every game starts out solved.
 *
 * Why not put the tiles in a random order? Because half of all orders can
 * never be solved, however hard you try! So make `moves` random slides
 * instead, the way you would mix up a real puzzle. Every slide can be undone,
 * so the puzzle can always be solved.
 *
 *   1. Start with `let result = tiles`.
 *   2. Repeat `moves` times:
 *        - Make a list of the indexes of every tile that can slide. Go
 *          through all the indexes of `result`: your `canSlide` knows.
 *        - Pick one of them at random: `random()` times the length of that
 *          list, rounded down, is a random place in it.
 *        - Slide it: `result = slide(result, …)`.
 *   3. Return `result`.
 *
 * Use `random()` as you would `Math.random()`. The checks pass their own
 * `random`, so they know what to expect.
 */
import type { Tiles } from '../../src/games/fifteen/types.ts'
import { slide } from './step03-slide.ts'
import { canSlide } from './step04-canSlide.ts'

export function shuffle(
  tiles: Tiles,
  moves: number,
  size: number,
  random: () => number = Math.random,
): Tiles {
  // TODO: replace this line.
  return tiles
}
