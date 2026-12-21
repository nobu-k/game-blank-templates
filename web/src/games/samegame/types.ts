/** The shapes of the game's data, and the numbers that define the game. */

export const COLS = 15
export const ROWS = 10
export const CLEAR_BONUS = 1000

export const COLOR_COUNTS = [3, 4, 5] as const
export type ColorCount = (typeof COLOR_COUNTS)[number]

export interface Tile {
  readonly id: number
  /** 0 is red, 1 yellow, 2 blue, 3 green and 4 purple. */
  readonly color: number
}

/** Tiles from bottom to top: `column[0]` lies on the floor. */
export type Column = readonly Tile[]

/** Columns from left to right, so a tile is found at `board[col][row]`. */
export type Board = readonly Column[]

/** A position on the board. Column 0 is on the left, row 0 at the bottom. */
export interface Cell {
  readonly col: number
  readonly row: number
}

export type BestScores = Readonly<Record<ColorCount, number>>

export interface Turn {
  readonly board: Board
  readonly score: number
  /** Whether this turn ended the game with a new best score. */
  readonly isRecord: boolean
}

export interface GameState {
  readonly colors: ColorCount
  readonly best: BestScores
  /** Every earlier turn, oldest first. */
  readonly past: readonly Turn[]
  readonly present: Turn
}
