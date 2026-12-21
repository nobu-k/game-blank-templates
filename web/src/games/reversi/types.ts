/** The shapes of the game's data, and the numbers that define the game. */

/** The board has SIZE rows and SIZE columns. */
export const SIZE = 8

/** Yellow plays round discs and goes first. Purple plays rings. */
export type Player = 'yellow' | 'purple'

export const PLAYERS: readonly Player[] = ['yellow', 'purple']

/** What a square holds: a player's disc, or null while it's empty. */
export type Square = Player | null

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
 * One step across the board: how many columns to the right and how many rows
 * down it goes. `{ col: 1, row: 0 }` is one square to the right, and
 * `{ col: 0, row: -1 }` one square up.
 */
export interface Direction {
  readonly col: number
  readonly row: number
}

/** The eight ways to go from a square: up, down, sideways and diagonally. */
export const DIRECTIONS: readonly Direction[] = [
  { col: 0, row: -1 }, // up
  { col: 1, row: -1 }, // up and to the right
  { col: 1, row: 0 }, // right
  { col: 1, row: 1 }, // down and to the right
  { col: 0, row: 1 }, // down
  { col: -1, row: 1 }, // down and to the left
  { col: -1, row: 0 }, // left
  { col: -1, row: -1 }, // up and to the left
]

/** How many discs each player has on the board. */
export type DiscCounts = Readonly<Record<Player, number>>

export const LEVELS = ['easy', 'medium', 'hard'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play yellow against the computer. 2: two people take turns. */
export type Players = 1 | 2

export interface Options {
  readonly players: Players
  readonly level: Level
}

/** A move that was played, and the discs it flipped. */
export interface Move {
  readonly player: Player
  readonly cell: Cell
  readonly flipped: readonly Cell[]
}

export interface GameState extends Options {
  readonly board: Board
  /** Whose turn it is, or null once the game is over. */
  readonly turn: Player | null
  /** The latest move, or null at the start. */
  readonly lastMove: Move | null
  /** Who had no move and had to pass right after the latest move, if anyone. */
  readonly passed: Player | null
}
