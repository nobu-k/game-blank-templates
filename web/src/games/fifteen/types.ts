/** The shapes of the game's data, and the numbers that define the game. */

/** How many tiles wide the puzzle is: 3 makes the 8 Puzzle, 4 the 15 Puzzle. */
export const SIZES = [3, 4] as const
export type Size = (typeof SIZES)[number]

/** How many random slides mix up a new puzzle. */
export const SHUFFLE_MOVES: Readonly<Record<Size, number>> = { 3: 200, 4: 600 }

/**
 * The tiles from left to right, row by row from the top. The gap is a 0, so
 * the solved 8 Puzzle is `[1, 2, 3, 4, 5, 6, 7, 8, 0]`.
 */
export type Tiles = readonly number[]

/** A place in the frame. Row 0 is at the top, column 0 on the left. */
export interface Cell {
  readonly row: number
  readonly col: number
}

/**
 * Which way an arrow key points, as a step in rows and columns: left is
 * `{ row: 0, col: -1 }`, down is `{ row: 1, col: 0 }`.
 */
export interface Direction {
  readonly row: number
  readonly col: number
}

/** The fewest moves for each size, or null before the first solve. */
export type BestMoves = Readonly<Record<Size, number | null>>

export interface GameState {
  readonly size: Size
  /** The tiles as this game began, for Restart. */
  readonly start: Tiles
  readonly tiles: Tiles
  /** The tiles before the last move, to say what it did. */
  readonly previous: Tiles | null
  /** Every tile that slid counts as one move. */
  readonly moves: number
  /** When the first move was made, in milliseconds as from Date.now(). */
  readonly startedAt: number | null
  readonly solvedAt: number | null
  /** A puzzle that began solved can't set a best. */
  readonly startedSolved: boolean
  readonly best: BestMoves
  /** Whether solving this game set a new best. */
  readonly isRecord: boolean
}
