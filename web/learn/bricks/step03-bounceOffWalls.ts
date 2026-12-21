/**
 * Step 3: bounce off the walls
 *
 * The ball is BALL_RADIUS (6) units from its middle to its edge. It touches
 * the left wall when its left edge, `ball.x - BALL_RADIUS`, is less than 0.
 * Then it has to go right: `vx` has to be positive. It goes on up or down as
 * before.
 *
 *     |\
 *     | \     Off the left wall, vx: -150 becomes vx: 150,
 *     | /     and vy stays as it is.
 *     |/
 *
 * In the same way, the ball touches the right wall when its right edge,
 * `ball.x + BALL_RADIUS`, is more than `width`. Then `vx` has to be
 * negative. At the top, where `ball.y - BALL_RADIUS` is less than 0, `vy`
 * has to be positive, so the ball goes down. The bottom is open: that's where
 * you can miss the ball.
 *
 * Why not turn the ball with `-vx`? On the next move after a bounce, the
 * ball can still be a little past the wall, and turning it again would send
 * it back in. `Math.abs(vx)` is `vx` without its minus sign, so it's
 * always positive, and `-Math.abs(vx)` is always negative.
 *
 * Right now the ball flies through the walls and off the field. Return a new
 * ball, such as `{ ...ball, vx: 150 }`: a copy of `ball` with another
 * `vx`.
 */
import { BALL_RADIUS } from '../../src/games/bricks/types.ts'
import type { Ball } from '../../src/games/bricks/types.ts'

export function bounceOffWalls(ball: Ball, width: number): Ball {
  // TODO: bounce off the left wall, the right wall and the top.
  return ball
}
