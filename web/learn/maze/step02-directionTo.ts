/**
 * Step 2: which way is that square?
 *
 * You can also walk by clicking or tapping a square, as long as it's right
 * next to you. Then the game needs to know which way to go. Return the
 * direction from `from` to `to`:
 *
 *                  (2, 1)
 *                   'up'
 *     (1, 2)        from        (3, 2)
 *     'left'       (2, 2)       'right'
 *                  (2, 3)
 *                  'down'
 *
 * If `to` isn't one of those four squares, return `undefined`: it's further
 * away, or diagonal, or the same square.
 *
 * `DIRECTIONS` is a list of the four: ['up', 'right', 'down', 'left']. Try
 * each with your `neighbor` from step 1, and see which one gets to `to`.
 *
 * Right now this always returns `undefined`, so clicking does nothing.
 */
import { DIRECTIONS } from '../../src/games/maze/types.ts'
import type { Cell, Direction } from '../../src/games/maze/types.ts'
import { neighbor } from './step01-neighbor.ts'

export function directionTo(from: Cell, to: Cell): Direction | undefined {
  // TODO: replace this line.
  return undefined
}
