/** The shapes of the game's data, and the numbers that define the game. */

/** The board is SIZE squares wide and SIZE squares high. */
export const SIZE = 4

/** The tile to make. After it, you can keep going. */
export const TARGET = 1024

/** One row of the board, from left to right. A 0 is an empty square. */
export type Row = readonly number[]

/** The rows from top to bottom, so the number on a square is `board[row][col]`. */
export type Board = readonly Row[]

/** A square on the board. Row 0 is at the top, column 0 on the left. */
export interface Cell {
  readonly row: number
  readonly col: number
}

/** The way an arrow key slides the tiles. */
export type Direction = 'left' | 'right' | 'up' | 'down'

/** A row after its tiles have merged, and the points the merges are worth. */
export interface MergedRow {
  readonly row: Row
  readonly points: number
}

/** A board after a move, and the points the merges are worth. */
export interface Moved {
  readonly board: Board
  readonly points: number
}

/** A board and score as they were after one move. */
export interface Turn {
  readonly board: Board
  readonly score: number
  /** The way the tiles slid to make this board; null at the start of a game. */
  readonly direction: Direction | null
  /** The square where the new tile appeared after the move, if one did. */
  readonly added: Cell | null
}

/** An arrow that changed nothing, so the board can show that it tried. */
export interface Blocked {
  readonly direction: Direction
  /** The turn it happened on. Once there is another, it no longer matters. */
  readonly turn: Turn
}

export interface GameState {
  readonly best: number
  /** The best score as this game began, to tell whether it beat it. */
  readonly bestBefore: number
  /** The turn before the last move, for Undo. Only one move can be taken back. */
  readonly previous: Turn | null
  readonly present: Turn
  /** Whether the player chose to play on after making the target tile. */
  readonly keepGoing: boolean
  readonly blocked: Blocked | null
  /** Whether the last change was an undo, to say so under the board. */
  readonly undone: boolean
  /** Counts the games, so the board can tell a new game from a move. */
  readonly round: number
}
