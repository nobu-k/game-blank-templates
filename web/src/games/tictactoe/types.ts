/** The shapes of the game's data, and the numbers that define the game. */

export type Mark = 'X' | 'O'

/**
 * The nine squares row by row, starting at the top left, so `board[4]` is the
 * center. Each square holds a mark, or null while it's empty.
 */
export type Board = readonly (Mark | null)[]

/** The numbers of three squares in a row, a column or a diagonal. */
export type Line = readonly [number, number, number]

/** Every way to get three in a row. */
export const LINES: readonly Line[] = [
  [0, 1, 2],
  [3, 4, 5],
  [6, 7, 8],
  [0, 3, 6],
  [1, 4, 7],
  [2, 5, 8],
  [0, 4, 8],
  [2, 4, 6],
]

export const EMPTY_BOARD: Board = Array<null>(9).fill(null)

export const LEVELS = ['easy', 'medium', 'hard'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play X against the computer. 2: two people take turns. */
export type Players = 1 | 2

/** Who X plays against: the computer at one of its levels, or a friend. */
export type Opponent = Level | 'friend'

/** How many games X won, O won, and nobody won. */
export interface Score {
  readonly X: number
  readonly O: number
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
  /** The square that got the latest mark, or null at the start. */
  readonly lastMove: number | null
  readonly tally: Tally
}
