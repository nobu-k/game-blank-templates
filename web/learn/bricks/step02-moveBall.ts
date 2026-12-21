/**
 * Step 2: move the ball
 *
 * The ball knows where its middle is, `x` and `y`, and how fast it goes:
 * `vx` units a second to the right, and `vy` units a second down. A
 * negative `vx` means it goes left, and a negative `vy` that it goes up.
 * This ball goes right and up:
 *
 *     { x: 100, y: 200, vx: 150, vy: -200 }
 *
 * The game calls this function many times a second, with the `seconds`
 * that went by. Return the ball moved on by that much time. In 0.5 seconds,
 * the ball above goes 75 to the right and 100 up:
 *
 *     { x: 175, y: 100, vx: 150, vy: -200 }
 *
 * Its speed, `vx` and `vy`, stays the same.
 *
 * Right now this returns the ball as it is, so a launched ball hangs in the
 * air. Return a new object, and leave `ball` itself as it is.
 */
import type { Ball } from '../../src/games/bricks/types.ts'

export function moveBall(ball: Ball, seconds: number): Ball {
  // TODO: move the ball.
  return ball
}
