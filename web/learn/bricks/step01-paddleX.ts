/**
 * Step 1: keep the paddle on the field
 *
 * The field is 480 units wide and 360 high. x counts from the left wall to
 * the right, and y from the top down, the way the screen does:
 *
 *     (0, 0) ------------------------------ (480, 0)
 *       |                                       |
 *       |                  o                    |
 *       |              (=======)                |
 *     (0, 360) ---------------------------- (480, 360)
 *
 * The paddle goes where you point with the mouse or a finger, or where the
 * arrow keys push it. That place is `target`, and the game asks this
 * function where the middle of the paddle should go.
 *
 * Return `target`, but keep the whole paddle on a field `width` units wide.
 * The paddle is PADDLE_WIDTH (72) wide, so its middle can't go further left
 * than 36, or further right than `width - 36`:
 *
 *     paddleX(240, 480)   is 240
 *     paddleX(10, 480)    is 36
 *     paddleX(470, 480)   is 444
 *
 * Right now this returns `target` as it is, so the paddle slides half off
 * the field at the walls, and all the way off with the keys.
 */
import { PADDLE_WIDTH } from '../../src/games/bricks/types.ts'

export function paddleX(target: number, width: number): number {
  // TODO: keep the paddle on the field.
  return target
}
