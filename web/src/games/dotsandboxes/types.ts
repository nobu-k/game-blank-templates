/** The shapes of the game's data, and the numbers that define the game. */

/** Boxes in a row and in a column: 3 × 3, 4 × 4 or 5 × 5. */
export const SIZES = [3, 4, 5] as const
export type Size = (typeof SIZES)[number]

/** Blue begins. With 1 player, you are blue and the computer is red. */
export type Player = 'blue' | 'red'

/**
 * A place on the board, measured in boxes. The top left dot is at
 * `{ x: 0, y: 0 }`, the dot to its right at `{ x: 1, y: 0 }`, and the
 * middle of the top left box at `{ x: 0.5, y: 0.5 }`.
 */
export interface Point {
  readonly x: number
  readonly y: number
}

/**
 * A line between two neighboring dots. It starts at the dot in column `col`
 * and row `row` (both counted from 0 at the top left) and goes `'across'` to
 * the dot on its right, or `'down'` to the dot below.
 */
export interface Line {
  readonly dir: 'across' | 'down'
  readonly col: number
  readonly row: number
}

/** A box, by the column and row of its top left dot. */
export interface Box {
  readonly col: number
  readonly row: number
}

/**
 * Who owns each box, row by row from the top: `owners[row][col]`. null while
 * nobody does.
 */
export type Owners = readonly (readonly (Player | null)[])[]

/** How many boxes each player owns. */
export interface Scores {
  readonly blue: number
  readonly red: number
}

/** One game in play. */
export interface GameState {
  /** Boxes in a row and in a column. */
  readonly size: number
  /** Every line drawn so far, oldest first. */
  readonly lines: readonly Line[]
  readonly owners: Owners
  /** Whose turn it is. */
  readonly turn: Player
}

export const LEVELS = ['easy', 'medium'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play blue against the computer. 2: two people take turns. */
export type Players = 1 | 2

export interface Options {
  readonly players: Players
  readonly level: Level
  readonly size: Size
}

/** A line that was drawn, who drew it, and how many boxes it took. */
export interface Move {
  readonly line: Line
  readonly player: Player
  readonly taken: number
}

/** What the page keeps track of: the options, the game, and how it got there. */
export interface Match extends Options {
  readonly game: GameState
  /** Every line of this game, oldest first. */
  readonly moves: readonly Move[]
}
