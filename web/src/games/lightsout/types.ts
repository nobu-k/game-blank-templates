/** The shapes of the game's data, and the numbers that define the game. */

/** The board sizes to choose from: 3 × 3, 4 × 4 and the classic 5 × 5. */
export const SIZES = [3, 4, 5] as const
export type Size = (typeof SIZES)[number]

export const DEFAULT_SIZE: Size = 5

/** How many random presses on a dark board make a new puzzle. */
export const PUZZLE_PRESSES: Readonly<Record<Size, number>> = {
  3: 6,
  4: 8,
  5: 10,
}

/**
 * Rows from top to bottom, each a list of lights from left to right: `true`
 * for a light that is on. So a light is found at `board[row][col]`.
 */
export type Board = readonly (readonly boolean[])[]

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/** The fewest presses that solved a puzzle of each size, once there is one. */
export type BestPresses = Readonly<Partial<Record<Size, number>>>

export interface Hint {
  /** The marked lights that haven't been pressed yet. */
  readonly cells: readonly Cell[]
  /** Whether only the bottom row was lit, so the marks are in the top row. */
  readonly isTopRow: boolean
}

export interface GameState {
  readonly size: Size
  readonly best: BestPresses
  /** The puzzle as it was dealt, for Restart. */
  readonly start: Board
  readonly board: Board
  readonly presses: number
  /** What the Hint button marked, or null when nothing is marked. */
  readonly hint: Hint | null
  /** Whether the board was just solved in fewer presses than ever before. */
  readonly isRecord: boolean
}
