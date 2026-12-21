/** The shapes of the game's data, and the numbers that define the game. */

/**
 * The field, in units. x counts from the left wall to the right, and y from
 * the top down, the way the screen does.
 */
export const WIDTH = 480
export const HEIGHT = 360

export const BALL_RADIUS = 6

export const PADDLE_WIDTH = 72
export const PADDLE_HEIGHT = 10
/** Where the top of the paddle is. */
export const PADDLE_Y = 328
/** How fast the keys move the paddle, in units a second. */
export const PADDLE_SPEED = 480

/**
 * How far from straight up the ball goes when it meets an end of the paddle:
 * 60 degrees. Math.sin and Math.cos take angles in radians, where half a turn
 * is Math.PI.
 */
export const MAX_ANGLE = Math.PI / 3

export const BRICK_COLS = 10
export const BRICK_ROWS = 5
export const BRICK_WIDTH = 44
export const BRICK_HEIGHT = 18
/** The space between two bricks, across and down. */
export const BRICK_GAP = 4
/** Where the top left corner of the top left brick is. */
export const WALL_LEFT = 2
export const WALL_TOP = 40

export const LIVES = 3

/** The ball: where its middle is, and how far it moves in a second. */
export interface Ball {
  readonly x: number
  readonly y: number
  /** Units a second to the right. Below 0, the ball goes left. */
  readonly vx: number
  /** Units a second down. Below 0, the ball goes up. */
  readonly vy: number
}

/** A rectangle by its top left corner and its size. */
export interface Rect {
  readonly x: number
  readonly y: number
  readonly width: number
  readonly height: number
}

export interface Brick extends Rect {
  /** 0 is the top row. The row sets the color, the mark and the points. */
  readonly row: number
}

/**
 * - serve: the ball waits on the paddle to be launched
 * - playing: the ball is moving
 * - paused: stopped, and can go on
 * - over: out of balls
 */
export type Status = 'serve' | 'playing' | 'paused' | 'over'

/** Why the ball waits on the paddle: a new game, a lost ball or a new level. */
export type Serve = 'start' | 'missed' | 'cleared'

/** Which way the keys push the paddle: -1 left, 0 not at all, 1 right. */
export type Steer = -1 | 0 | 1

export interface GameState {
  readonly ball: Ball
  /** Where the middle of the paddle is. */
  readonly paddle: number
  readonly steer: Steer
  /** The bricks still standing. */
  readonly bricks: readonly Brick[]
  /** The last few bricks broken, oldest first, so the page can burst them. */
  readonly broken: readonly Brick[]
  /** How many bricks this game has broken. */
  readonly hits: number
  readonly lives: number
  readonly level: number
  readonly score: number
  readonly best: number
  readonly status: Status
  readonly serve: Serve
  /** Whether this game ended with a new best score. */
  readonly isRecord: boolean
}
