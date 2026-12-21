/** The shapes of the game's data, and the numbers that define the game. */

/** How many colors there are: 0 red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white. */
export const COLORS = 6

/** Squares across and down on the small, medium and large boards. */
export const SIZES = [10, 14, 18] as const
export type Size = (typeof SIZES)[number]

export const DEFAULT_SIZE: Size = 14

export const SIZE_NAMES: Readonly<Record<Size, string>> = {
  10: 'Small',
  14: 'Medium',
  18: 'Large',
}

/** The most moves a board of each size may take. */
export const MOVE_LIMITS: Readonly<Record<Size, number>> = {
  10: 19,
  14: 25,
  18: 32,
}

/**
 * Rows from top to bottom, each a list of colors from left to right. So the
 * color of a square is found at `board[row][col]`.
 */
export type Board = readonly (readonly number[])[]

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/** Where the player's region starts: the top-left square. */
export const CORNER: Cell = { col: 0, row: 0 }

/** The fewest moves that filled a board of each size, once there is one. */
export type BestMoves = Readonly<Partial<Record<Size, number>>>

/** What the last move did, for the line under the board. */
export interface LastMove {
  readonly color: number
  /** How many squares joined the region. */
  readonly gained: number
}

export interface GameState {
  readonly size: Size
  readonly best: BestMoves
  /** The board as it was dealt, for Restart. */
  readonly start: Board
  readonly board: Board
  readonly moves: number
  /** The color the Hint button suggests, or null when it wasn't pressed. */
  readonly hint: number | null
  readonly last: LastMove | null
  /** Whether the board was just filled in fewer moves than ever before. */
  readonly isRecord: boolean
}
