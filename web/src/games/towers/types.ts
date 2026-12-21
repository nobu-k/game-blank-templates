/** The shapes of the game's data, and the numbers that define the game. */

/** How many discs a game can have. */
export const SIZES = [3, 4, 5, 6, 7] as const
export type Size = (typeof SIZES)[number]

export const DEFAULT_SIZE: Size = 4

/** What the pegs are called on the page: pegs[0] is the left one. */
export const PEG_NAMES = ['left', 'middle', 'right'] as const

/**
 * The discs on one peg, from the bottom up, so the last one is on top. A disc
 * is a number, its size: 1 is the smallest. A tower of three discs is
 * [3, 2, 1].
 */
export type Peg = readonly number[]

/** The three pegs, from left to right. */
export type Pegs = readonly Peg[]

/** Taking the top disc off peg number `from` and putting it on peg `to`. */
export interface Move {
  readonly from: number
  readonly to: number
}

/** The fewest moves that took the tower across, for each number of discs. */
export type BestMoves = Readonly<Partial<Record<Size, number>>>

/** How long Watch takes for each move, in seconds: quicker with more discs. */
export const WATCH_SECONDS: Readonly<Record<Size, number>> = {
  3: 0.7,
  4: 0.55,
  5: 0.42,
  6: 0.32,
  7: 0.24,
}

/** What just happened, for the line under the board and the animations. */
export type GameEvent =
  | { readonly type: 'lifted'; readonly peg: number }
  | {
      readonly type: 'moved'
      readonly move: Move
      readonly disc: number
      /** Whether it was dragged there, rather than lifted and dropped. */
      readonly isDragged: boolean
    }
  | { readonly type: 'putBack'; readonly peg: number }
  | { readonly type: 'refused'; readonly move: Move }
  | { readonly type: 'empty'; readonly peg: number }
  /** A peg was picked while the board showed the solver's game. */
  | { readonly type: 'busy' }

/** Watch: the solver's plan, played from the start. */
export interface Watch {
  readonly plan: readonly Move[]
  /** How many moves of the plan have been made. */
  readonly done: number
  /** Seconds since the move in hand began, or since the start. */
  readonly seconds: number
  readonly isPaused: boolean
  /**
   * Null while it plays. Then 'solved' or 'unsolved' when the plan has run
   * out, or 'refused' when its next move wasn't allowed.
   */
  readonly ending: 'solved' | 'unsolved' | 'refused' | null
}

export interface GameState {
  readonly size: Size
  readonly pegs: Pegs
  /** The peg whose top disc is lifted, or null. */
  readonly lifted: number | null
  readonly moves: number
  readonly best: BestMoves
  /** Whether the tower just got across in fewer moves than ever before. */
  readonly isRecord: boolean
  readonly last: GameEvent | null
  /** The solver's game, while Watch shows it. Null in a game of your own. */
  readonly watch: Watch | null
  /** Counts the games, so that each starts with fresh discs to animate. */
  readonly round: number
}
