/**
 * Step 5: find out whether the ball touches something
 *
 * The paddle and the bricks are rectangles. `rect.x` and `rect.y` are its
 * top left corner, so it reaches from `rect.x` to `rect.x + rect.width`
 * across, and from `rect.y` to `rect.y + rect.height` down.
 *
 * Take the ball as the square around it, from `ball.x - BALL_RADIUS` to
 * `ball.x + BALL_RADIUS` across, and from `ball.y - BALL_RADIUS` to
 * `ball.y + BALL_RADIUS` down.
 *
 *        rect.x               rect.x + rect.width
 *          +--------------------+   rect.y
 *          |                    |
 *          +--------------------+   rect.y + rect.height
 *                            [o]
 *
 * The ball touches the rectangle when all four of these are true:
 *
 *   - the ball's right edge is right of the rectangle's left edge
 *   - the ball's left edge is left of the rectangle's right edge
 *   - the ball's bottom edge is below the rectangle's top edge
 *   - the ball's top edge is above the rectangle's bottom edge
 *
 * Right now this always says `false`, so the ball falls through the paddle.
 */
import { BALL_RADIUS } from '../../src/games/bricks/types.ts'
import type { Ball, Rect } from '../../src/games/bricks/types.ts'

export function overlaps(ball: Ball, rect: Rect): boolean {
  // TODO: replace this line.
  return false
}
