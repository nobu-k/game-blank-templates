/** The shapes of the game's data, and the numbers that define the game. */

export const COLS = 20
export const ROWS = 15

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

export type Direction = 'up' | 'down' | 'left' | 'right'

/** The cells the snake is on, head first and tail last. */
export type Snake = readonly Cell[]

/** Where every game starts: in the middle row, heading right. */
export const START_SNAKE: Snake = [
  { col: 5, row: 7 },
  { col: 4, row: 7 },
  { col: 3, row: 7 },
]
export const START_DIRECTION: Direction = 'right'

/** How many key presses can wait for the snake's next moves. */
export const MAX_TURNS = 3

/**
 * - ready: waiting for the first key press
 * - playing: moving
 * - paused: stopped, and can go on
 * - over: ended, see `ending`
 */
export type Status = 'ready' | 'playing' | 'paused' | 'over'

/** Why a game ended: the snake hit a wall or itself, or it fills the board. */
export type Ending = 'wall' | 'self' | 'full'

export interface GameState {
  readonly snake: Snake
  /** The way the snake went on its last move. */
  readonly direction: Direction
  /** Turns asked for that the snake hasn't made yet, oldest first. */
  readonly turns: readonly Direction[]
  /** Only missing when the snake fills the whole board. */
  readonly food: Cell | undefined
  readonly score: number
  readonly best: number
  readonly status: Status
  /** Seconds since the snake last moved. */
  readonly wait: number
  readonly ending?: Ending
  /** Whether this game ended with a new best score. */
  readonly isRecord: boolean
  /** Counts the games played, so the page knows when a new snake starts. */
  readonly round: number
}
