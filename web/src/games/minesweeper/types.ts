/** The shapes of the game's data, and the numbers that define the game. */

/** One square of the board. */
export interface Square {
  readonly isMine: boolean
  readonly isRevealed: boolean
  readonly isFlagged: boolean
}

/**
 * Rows from top to bottom, each a list of squares from left to right, so the
 * square at a cell is `board[row][col]`. Boards are square: as many rows as
 * columns.
 */
export type Board = readonly (readonly Square[])[]

/** A position on the board. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

export const LEVELS = [
  { id: 'beginner', name: 'Beginner', size: 9, mines: 10 },
  { id: 'intermediate', name: 'Intermediate', size: 16, mines: 40 },
] as const

export type Level = (typeof LEVELS)[number]
export type LevelId = Level['id']

/** The best time in seconds for each level that has been won. */
export type BestTimes = Readonly<Partial<Record<LevelId, number>>>

/** Before the first click, during the game, and after it. */
export type Phase = 'ready' | 'playing' | 'won' | 'lost'

export interface GameState {
  readonly level: LevelId
  readonly board: Board
  readonly phase: Phase
  /** Picks the random numbers that place the mines on the first click. */
  readonly seed: number
  /** When the first square was revealed and when the game ended, in ms. */
  readonly startedAt: number | null
  readonly endedAt: number | null
  /** The mines that were set off, if the game was lost. */
  readonly exploded: readonly Cell[]
  readonly best: BestTimes
  /** Whether this game was won with a new best time. */
  readonly isRecord: boolean
}
