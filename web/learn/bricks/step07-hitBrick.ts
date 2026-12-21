/**
 * Step 7: hit a brick
 *
 * `bricks` is the list of bricks still standing. Return the index of the
 * first brick in the list that the ball touches: 0 for the first brick, 1 for
 * the second, and so on. Return -1 if it touches none. The game then breaks
 * that brick.
 *
 * Right now this always returns -1, so the ball flies through the bricks as
 * if they weren't there.
 */
import type { Ball, Brick } from '../../src/games/bricks/types.ts'
import { overlaps } from './step05-overlaps.ts'

export function hitBrick(ball: Ball, bricks: readonly Brick[]): number {
  // TODO: replace this line.
  return -1
}
