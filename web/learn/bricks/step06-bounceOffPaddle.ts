/**
 * Step 6: aim with the paddle
 *
 * Where the ball lands on the paddle sets where it goes next. In the middle,
 * it goes straight up. Toward an end, it goes off more to that side, up to
 * MAX_ANGLE, which is 60 degrees from straight up, at the very end:
 *
 *        \ 60°          |          60° /
 *          \            |            /
 *            (=========================)
 *          -1    -0.5    0     0.5     1     offset
 *
 * The ball keeps its speed: only its direction changes. This is the biggest
 * step, so take your time. One way to do it:
 *
 *   1. If the ball doesn't touch the paddle, return it as it is. Your
 *      `overlaps` tells you.
 *   2. Find the middle of the paddle: `paddle.x + paddle.width / 2`.
 *   3. Find the offset: how far the ball's middle is right of the paddle's
 *      middle, divided by half the paddle's width. It's -1 at the left end,
 *      0 in the middle and 1 at the right end.
 *   4. The angle is `offset * MAX_ANGLE`.
 *   5. The speed is `Math.sqrt(ball.vx * ball.vx + ball.vy * ball.vy)`.
 *   6. Return the ball with `vx: speed * Math.sin(angle)` and
 *      `vy: -speed * Math.cos(angle)`. Math.sin and Math.cos split the
 *      speed into how much goes sideways and how much goes up. `vy` is
 *      negative because the ball goes up.
 *
 * Right now the ball bounces straight back, like a ball off a mirror,
 * wherever it lands, so you can't aim.
 */
import { MAX_ANGLE } from '../../src/games/bricks/types.ts'
import type { Ball, Rect } from '../../src/games/bricks/types.ts'
import { overlaps } from './step05-overlaps.ts'

export function bounceOffPaddle(ball: Ball, paddle: Rect): Ball {
  // TODO: send the ball off at an angle.
  if (overlaps(ball, paddle)) return { ...ball, vy: -Math.abs(ball.vy) }
  return ball
}
