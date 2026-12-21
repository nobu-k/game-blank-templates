/** The shapes of the game's data, and the numbers that define the game. */

/** The well is 10 columns wide and 20 rows deep. */
export const COLS = 10
export const ROWS = 20

/**
 * A position in the well, or in a piece's box. Column 0 is on the left, and
 * row 0 at the top, so rows count down the screen.
 */
export interface Cell {
  readonly col: number
  readonly row: number
}

/** The seven shapes of four blocks, named after the letters they look like. */
export type Shape = 'I' | 'O' | 'T' | 'S' | 'Z' | 'J' | 'L'

export const SHAPES: readonly Shape[] = ['I', 'O', 'T', 'S', 'Z', 'J', 'L']

/**
 * Each shape's four blocks as it first appears, in a square box with its top
 * left corner at { col: 0, row: 0 }:
 *
 *     I . . . .   O # #   T . # .   S . # #   Z # # .   J # . .   L . . #
 *       # # # #     # #     # # #     # # .     . # #     # # #     # # #
 *       . . . .             . . .     . . .     . . .     . . .     . . .
 *       . . . .
 */
export const BLOCKS: Record<Shape, readonly Cell[]> = {
  I: [
    { col: 0, row: 1 },
    { col: 1, row: 1 },
    { col: 2, row: 1 },
    { col: 3, row: 1 },
  ],
  O: [
    { col: 0, row: 0 },
    { col: 1, row: 0 },
    { col: 0, row: 1 },
    { col: 1, row: 1 },
  ],
  T: [
    { col: 1, row: 0 },
    { col: 0, row: 1 },
    { col: 1, row: 1 },
    { col: 2, row: 1 },
  ],
  S: [
    { col: 1, row: 0 },
    { col: 2, row: 0 },
    { col: 0, row: 1 },
    { col: 1, row: 1 },
  ],
  Z: [
    { col: 0, row: 0 },
    { col: 1, row: 0 },
    { col: 1, row: 1 },
    { col: 2, row: 1 },
  ],
  J: [
    { col: 0, row: 0 },
    { col: 0, row: 1 },
    { col: 1, row: 1 },
    { col: 2, row: 1 },
  ],
  L: [
    { col: 2, row: 0 },
    { col: 0, row: 1 },
    { col: 1, row: 1 },
    { col: 2, row: 1 },
  ],
}

/** How many cells wide and high each shape's box is. A piece turns in it. */
export const BOX_SIZES: Record<Shape, number> = {
  I: 4,
  O: 2,
  T: 3,
  S: 3,
  Z: 3,
  J: 3,
  L: 3,
}

/** A piece: its blocks in its box, and where in the well the box is. */
export interface Piece {
  readonly shape: Shape
  /** Where the four blocks are in the box, which changes as the piece turns. */
  readonly blocks: readonly Cell[]
  /** The column of the box's left edge in the well. */
  readonly col: number
  /** The row of the box's top edge in the well. */
  readonly row: number
}

/** One cell of the well: the shape of the block that landed there, or null. */
export type Square = Shape | null

/** The well, row by row from the top, so `well[row][col]` is one square. */
export type Well = readonly (readonly Square[])[]

/** What `nextFromBag` returns: the shape to play, and what's left in the bag. */
export interface Draw {
  readonly shape: Shape
  readonly bag: readonly Shape[]
}

/** How long a piece can lie on something before it locks, in seconds. */
export const LOCK_SECONDS = 0.5

/** How long full rows flash before they disappear, in seconds. */
export const CLEAR_SECONDS = 0.3

/** Every this many rows cleared, the level goes up. */
export const ROWS_PER_LEVEL = 10

/**
 * - ready: waiting for the first key press
 * - playing: pieces fall
 * - paused: stopped, and can go on
 * - over: a new piece didn't fit in the well
 */
export type Status = 'ready' | 'playing' | 'paused' | 'over'

/** What the last piece that landed did, for the line under the well. */
export interface Clear {
  readonly lines: number
  readonly points: number
  /** The level it reached, if it went up. */
  readonly level?: number
}

export interface GameState {
  readonly well: Well
  /** The piece that falls. Missing while full rows flash. */
  readonly piece: Piece | undefined
  /** The shape that comes after this piece. */
  readonly next: Shape
  /** The shapes not yet played in this round of seven. */
  readonly bag: readonly Shape[]
  /** The rows that flash before they go. Empty most of the time. */
  readonly clearing: readonly number[]
  readonly score: number
  /** How many rows have been cleared. The level goes up every ten. */
  readonly lines: number
  readonly best: number
  readonly status: Status
  /**
   * Seconds since the piece last fell a row, or since full rows started to
   * flash.
   */
  readonly wait: number
  readonly lastClear?: Clear
  /** Whether this game ended with a new best score. */
  readonly isRecord: boolean
}
