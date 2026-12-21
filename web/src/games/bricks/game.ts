/**
 * The logic of Bricks as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import {
  BALL_RADIUS,
  BRICK_COLS,
  BRICK_GAP,
  BRICK_HEIGHT,
  BRICK_ROWS,
  BRICK_WIDTH,
  MAX_ANGLE,
  PADDLE_WIDTH,
  WALL_LEFT,
  WALL_TOP,
} from './types.ts'
import type { Ball, Brick, Rect } from './types.ts'

/**
 * Where the middle of the paddle goes when the player points at `target`: as
 * close to it as it can be with the whole paddle on a field `width` wide.
 */
export function paddleX(target: number, width: number): number {
  const half = PADDLE_WIDTH / 2
  return Math.min(Math.max(target, half), width - half)
}

/** The ball `seconds` later, gone on in a straight line. */
export function moveBall(ball: Ball, seconds: number): Ball {
  return {
    ...ball,
    x: ball.x + ball.vx * seconds,
    y: ball.y + ball.vy * seconds,
  }
}

/**
 * The ball turned back into a field `width` wide where it touches the left
 * wall, the right wall or the top. The bottom is open.
 */
export function bounceOffWalls(ball: Ball, width: number): Ball {
  let { vx, vy } = ball
  if (ball.x - BALL_RADIUS < 0) vx = Math.abs(vx)
  if (ball.x + BALL_RADIUS > width) vx = -Math.abs(vx)
  if (ball.y - BALL_RADIUS < 0) vy = Math.abs(vy)
  return { ...ball, vx, vy }
}

/** Whether all of the ball has dropped below a field `height` high. */
export function ballLost(ball: Ball, height: number): boolean {
  return ball.y - BALL_RADIUS > height
}

/** Whether the ball, taken as the square around it, touches `rect`. */
export function overlaps(ball: Ball, rect: Rect): boolean {
  return (
    ball.x + BALL_RADIUS > rect.x &&
    ball.x - BALL_RADIUS < rect.x + rect.width &&
    ball.y + BALL_RADIUS > rect.y &&
    ball.y - BALL_RADIUS < rect.y + rect.height
  )
}

/**
 * The ball after it meets the paddle: going up again, at the same speed, at
 * an angle set by where it lands. Straight up in the middle, and MAX_ANGLE to
 * the side at the ends. A ball that doesn't touch the paddle goes on as it is.
 */
export function bounceOffPaddle(ball: Ball, paddle: Rect): Ball {
  if (!overlaps(ball, paddle)) return ball
  const middle = paddle.x + paddle.width / 2
  const offset = (ball.x - middle) / (paddle.width / 2)
  const angle = offset * MAX_ANGLE
  const speed = Math.sqrt(ball.vx * ball.vx + ball.vy * ball.vy)
  return { ...ball, vx: speed * Math.sin(angle), vy: -speed * Math.cos(angle) }
}

/** The index of the first brick in `bricks` the ball touches, or -1. */
export function hitBrick(ball: Ball, bricks: readonly Brick[]): number {
  return bricks.findIndex((brick) => overlaps(ball, brick))
}

/**
 * The ball after it hits `brick`: sent back out of the side it went in
 * through, which is the side it is least far in from.
 */
export function bounceOffBrick(ball: Ball, brick: Rect): Ball {
  const fromLeft = ball.x + BALL_RADIUS - brick.x
  const fromRight = brick.x + brick.width - (ball.x - BALL_RADIUS)
  const fromTop = ball.y + BALL_RADIUS - brick.y
  const fromBottom = brick.y + brick.height - (ball.y - BALL_RADIUS)
  const least = Math.min(fromLeft, fromRight, fromTop, fromBottom)
  if (least === fromLeft) return { ...ball, vx: -Math.abs(ball.vx) }
  if (least === fromRight) return { ...ball, vx: Math.abs(ball.vx) }
  if (least === fromTop) return { ...ball, vy: -Math.abs(ball.vy) }
  return { ...ball, vy: Math.abs(ball.vy) }
}

/** The points for a brick in `row`: 10 in the bottom row, 10 more each row up. */
export function brickPoints(row: number): number {
  return (BRICK_ROWS - row) * 10
}

/**
 * The bricks a level starts with: BRICK_ROWS rows of BRICK_COLS, row by row
 * from the top, and each row from left to right.
 */
export function buildWall(): Brick[] {
  const bricks: Brick[] = []
  for (let row = 0; row < BRICK_ROWS; row++) {
    for (let col = 0; col < BRICK_COLS; col++) {
      bricks.push({
        row,
        x: WALL_LEFT + col * (BRICK_WIDTH + BRICK_GAP),
        y: WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP),
        width: BRICK_WIDTH,
        height: BRICK_HEIGHT,
      })
    }
  }
  return bricks
}

/** How fast the ball goes on `level`, in units a second. */
export function speedFor(level: number): number {
  return Math.min(240 + level * 30, 450)
}
