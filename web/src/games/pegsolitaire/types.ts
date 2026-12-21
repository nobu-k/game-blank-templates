/** The shapes of the game's data, and the numbers that define the game. */

/** The board is drawn on a square grid of this many columns and rows. */
export const SIZE = 7

/**
 * Rows from top to bottom, each a list of holes from left to right: `true`
 * for a hole with a peg in it. So a hole is found at `board[row][col]`. The
 * corners of the grid are not part of the board, and are always `false`.
 */
export type Board = readonly (readonly boolean[])[]

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/** The hole in the middle of the board: empty at the start, best at the end. */
export const CENTER: Cell = { col: 3, row: 3 }

export interface GameState {
  /** Every board of this game, oldest first. The last one is in play. */
  readonly history: readonly Board[]
  /** The peg picked to jump with, or null when none is. */
  readonly picked: Cell | null
  /** The fewest pegs ever left at the end of a game. Null until one ends. */
  readonly best: number | null
  /** Whether this game just ended with fewer pegs left than ever before. */
  readonly isRecord: boolean
}
