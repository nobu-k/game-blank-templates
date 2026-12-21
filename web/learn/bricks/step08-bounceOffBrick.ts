/**
 * Step 8: bounce off a brick
 *
 * When the ball hits a brick, it bounces back out of the side it came in
 * through. Which side is that? The ball moves only a little at a time, so it
 * never gets far into the brick. The side it came through is the side it
 * reaches least far past:
 *
 *                    fromTop
 *                +-------------+
 *       fromLeft |    brick    | fromRight
 *                +---------[o]-+
 *                    fromBottom      the least, so the ball came from below
 *
 * One way to do it:
 *
 *   1. Work out how far the ball reaches past each side:
 *        fromLeft   = ball.x + BALL_RADIUS - brick.x
 *        fromRight  = brick.x + brick.width - (ball.x - BALL_RADIUS)
 *        fromTop    = ball.y + BALL_RADIUS - brick.y
 *        fromBottom = brick.y + brick.height - (ball.y - BALL_RADIUS)
 *   2. Find the least of the four with Math.min, which takes any number of
 *      numbers.
 *   3. If it's `fromLeft`, send the ball back left: make `vx` negative, with
 *      Math.abs as in step 3. If it's `fromRight`, send it right. If it's
 *      `fromTop`, send it up: make `vy` negative. Otherwise send it down.
 *
 * Right now the ball goes on as it was, so it ploughs through the wall and
 * breaks every brick in its way.
 */
import { BALL_RADIUS } from '../../src/games/bricks/types.ts'
import type { Ball, Rect } from '../../src/games/bricks/types.ts'

export function bounceOffBrick(ball: Ball, brick: Rect): Ball {
  // TODO: send the ball back out.
  return ball
}
