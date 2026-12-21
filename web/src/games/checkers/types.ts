/** The shapes of the game's data, and the numbers that define the game. */

/** The board has SIZE rows and SIZE columns. */
export const SIZE = 8

/**
 * Yellow plays solid pieces from the bottom of the board, and moves first.
 * Blue plays rings from the top.
 */
export type Player = 'yellow' | 'blue'

export const PLAYERS: readonly Player[] = ['yellow', 'blue']

/** A piece on the board. A king can move backwards too. */
export interface Piece {
  readonly player: Player
  readonly isKing: boolean
}

/** What a square holds: a piece, or null while it's empty. */
export type Square = Piece | null

/**
 * Rows from top to bottom, each a list of squares from left to right, so the
 * square at a cell is `board[row][col]`.
 */
export type Board = readonly (readonly Square[])[]

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/**
 * One diagonal step across the board: how many columns to the right and how
 * many rows down it goes. `{ col: 1, row: -1 }` is up and to the right.
 */
export interface Direction {
  readonly col: number
  readonly row: number
}

/**
 * One move of one piece, from a square to another. A jump also takes the
 * piece it jumps over: `captured` is where that piece stands, or null for a
 * move without a jump.
 */
export interface Move {
  readonly from: Cell
  readonly to: Cell
  readonly captured: Cell | null
}

/** How many pieces each player has on the board. */
export type PieceCounts = Readonly<Record<Player, number>>

export const LEVELS = ['easy', 'medium'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play yellow against the computer. 2: two people take turns. */
export type Players = 1 | 2

export interface Options {
  readonly players: Players
  readonly level: Level
}

/**
 * After this many turns in a row in which nobody captures and only kings
 * move, the game is a draw.
 */
export const DRAW_TURNS = 40

/** A move that was made, with what it did, so it can be shown. */
export interface LastMove {
  readonly player: Player
  readonly move: Move
  /** The piece the move took, as it was. */
  readonly taken: Piece | null
  /** Whether the piece became a king on this move. */
  readonly crowned: boolean
  /** Counts the moves of the game, so each one gets a fresh animation. */
  readonly count: number
}

export interface GameState extends Options {
  readonly board: Board
  /** Whose turn it is. */
  readonly turn: Player
  /** The piece that has just jumped and must keep jumping, if any. */
  readonly chain: Cell | null
  /** The piece picked up to move, if any. */
  readonly picked: Cell | null
  readonly lastMove: LastMove | null
  /** Turns in a row without a capture, in which only kings moved. */
  readonly quietTurns: number
}
