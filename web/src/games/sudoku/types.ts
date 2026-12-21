/** The shapes of the game's data, and the numbers that define the game. */

export const LEVELS = ['easy', 'medium', 'hard'] as const
export type Level = (typeof LEVELS)[number]

/**
 * The 81 cells row by row, from the top left corner: cell 0 is the top left
 * one, cell 8 the top right one and cell 80 the bottom right one. Each holds a
 * digit from 1 to 9, or 0 if it's empty.
 */
export type Grid = readonly number[]

/** The pencil marks in one cell: the digits the player thinks might go there. */
export type Marks = readonly number[]

/** Where the player is on the grid. Row 0 is at the top, column 0 on the left. */
export interface Position {
  readonly row: number
  readonly col: number
}

/** A digit that has to go in a cell, because it's the only one that fits there. */
export interface Single {
  readonly cell: number
  readonly digit: number
}

/** The fastest solve for each level in seconds, or null before the first one. */
export type BestTimes = Readonly<Record<Level, number | null>>

/** What the last action did, when the line under the grid should say so. */
export type Notice =
  | { readonly type: 'hint'; readonly cell: number; readonly digit: number }
  | { readonly type: 'wrong'; readonly cell: number }
  | { readonly type: 'stuck' }
  | { readonly type: 'given' }
  | { readonly type: 'filled' }
  | { readonly type: 'noSolution' }

export interface GameState {
  readonly level: Level
  /** Which puzzle of the level this is: its index in PUZZLES[level]. */
  readonly number: number
  /** The digits the puzzle came with, which can't change. */
  readonly givens: Grid
  readonly solution: Grid
  /** The givens and the player's digits. */
  readonly grid: Grid
  /** The pencil marks of every cell. They show only while the cell is empty. */
  readonly marks: readonly Marks[]
  readonly selected: Position | null
  /** Whether typing a digit pencils it in rather than writing it. */
  readonly pencil: boolean
  readonly hints: number
  /** When the game began and ended, in milliseconds as from Date.now(). */
  readonly startedAt: number
  readonly endedAt: number | null
  /** The solver's grid once the player gives up. */
  readonly shown: Grid | null
  readonly best: BestTimes
  /** Whether solving this game set a new best. */
  readonly isRecord: boolean
  readonly notice: Notice | null
}
