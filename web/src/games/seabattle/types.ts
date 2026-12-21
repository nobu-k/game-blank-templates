/** The shapes of the game's data, and the numbers that define the game. */

/** The grid has SIZE columns and SIZE rows. */
export const SIZE = 10

/** How long each ship of a fleet is, in the order they're placed. */
export const FLEET: readonly number[] = [5, 4, 3, 3, 2]

/** What the ships are called, in the same order as FLEET. */
export const SHIP_NAMES: readonly string[] = [
  'carrier',
  'cruiser',
  'frigate',
  'submarine',
  'patrol boat',
]

/** A square of a grid. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/** An 'across' ship goes right from its start, a 'down' ship downwards. */
export type Direction = 'across' | 'down'

export const DIRECTIONS: readonly Direction[] = ['across', 'down']

export interface Ship {
  /** The square at its left end, or at its top end if it goes down. */
  readonly start: Cell
  /** How many squares long it is. */
  readonly length: number
  readonly direction: Direction
}

/** The ships of one side, in the order of FLEET. */
export type Fleet = readonly Ship[]

/** What a shot found: nothing, a ship, or the last square of a ship. */
export type ShotResult = 'miss' | 'hit' | 'sunk'

/** Easy fires at random. Hard hunts around its hits. */
export const LEVELS = ['easy', 'hard'] as const
export type Level = (typeof LEVELS)[number]

/** How many games you won and lost. */
export interface Score {
  readonly wins: number
  readonly losses: number
}

/** A score for each level. */
export type Tally = Readonly<Record<Level, Score>>

/** First you place your fleet, then the battle begins. */
export type Phase = 'placing' | 'battle'

export interface GameState {
  readonly level: Level
  readonly tally: Tally
  readonly phase: Phase
  /** Which way the next ship you place points. */
  readonly direction: Direction
  /** Your ships: the ones placed so far, while placing. */
  readonly playerFleet: Fleet
  readonly computerFleet: Fleet
  /** The squares you fired at on the computer's grid, oldest first. */
  readonly playerShots: readonly Cell[]
  /** The squares the computer fired at on your grid, oldest first. */
  readonly computerShots: readonly Cell[]
}
