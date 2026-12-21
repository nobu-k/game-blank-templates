/** The shapes of the game's data, and the numbers that define the game. */

/** Pegs in a code, and in every guess. */
export const CODE_LENGTH = 4
/** Colors to choose from: 0 is red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white. */
export const COLORS = 6
/** Guesses before the game is lost. */
export const MAX_GUESSES = 10

/** A code or a guess: its color numbers from left to right, such as `[0, 2, 2, 5]`. */
export type Code = readonly number[]

/** What the game says about a guess. */
export interface Answer {
  /** Pegs of a right color in the right place. */
  readonly rightPlace: number
  /** Pegs of a right color in the wrong place. */
  readonly wrongPlace: number
}

/** A guess that was checked, and the game's answer to it. */
export interface Turn {
  readonly guess: Code
  readonly answer: Answer
}

/** `'gaveUp'`: the player asked to see the code. */
export type Status = 'playing' | 'won' | 'lost' | 'gaveUp'

export interface GameState {
  /** The hidden code. */
  readonly code: Code
  /** Every checked guess, oldest first. */
  readonly history: readonly Turn[]
  /** The pegs picked so far for the next guess. */
  readonly guess: Code
  readonly status: Status
  /** The fewest guesses a game was won in, or null before the first win. */
  readonly best: number | null
  /** Whether this game was won with a new best. */
  readonly isRecord: boolean
  /** Goes up with every new game, so the page can tell the rows apart from the last game's. */
  readonly round: number
}
