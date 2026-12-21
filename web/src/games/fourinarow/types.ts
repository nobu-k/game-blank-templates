/** The shapes of the game's data, and the numbers that define the game. */

/** Red always begins. Red discs are round, yellow ones square. */
export type Disc = 'red' | 'yellow'

export const COLS = 7
export const ROWS = 6

/**
 * The grid row by row, starting at the top: `board[row][col]`. Row 0 is the
 * top row and row 5 the bottom one, column 0 is on the left. Each space holds
 * a disc, or null while it's empty.
 */
export type Board = readonly (readonly (Disc | null)[])[]

export interface Cell {
  readonly col: number
  readonly row: number
}

/** How far one step goes, such as `{ col: 1, row: 0 }` for one to the right. */
export type Direction = Cell

/**
 * The four ways a line can run. The other four (left, up, …) are the same
 * lines walked from the other end.
 */
export const DIRECTIONS: readonly Direction[] = [
  { col: 1, row: 0 },
  { col: 0, row: 1 },
  { col: 1, row: 1 },
  { col: 1, row: -1 },
]

/** Who got four in a row, and where. */
export interface Win {
  readonly disc: Disc
  readonly cells: readonly Cell[]
}

export const EMPTY_BOARD: Board = Array.from({ length: ROWS }, () =>
  Array<null>(COLS).fill(null),
)

export const LEVELS = ['easy', 'medium', 'hard'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play red against the computer. 2: two people take turns. */
export type Players = 1 | 2

/** Who red plays against: the computer at one of its levels, or a friend. */
export type Opponent = Level | 'friend'

/** How many games red won, yellow won, and nobody won. */
export interface Score {
  readonly red: number
  readonly yellow: number
  readonly draws: number
}

/** A score for each opponent. */
export type Tally = Readonly<Record<Opponent, Score>>

export interface Options {
  readonly players: Players
  readonly level: Level
}

export interface GameState extends Options {
  readonly board: Board
  /** The latest disc and its column, or null at the start. */
  readonly lastMove: { readonly col: number; readonly disc: Disc } | null
  readonly tally: Tally
}
