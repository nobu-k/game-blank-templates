/** The shapes of the game's data, and the numbers that define the game. */

/** Cards in a row and in a column. 4 × 4 makes 8 pairs, and 6 × 6 makes 18. */
export const SIZES = [4, 6] as const
export type Size = (typeof SIZES)[number]

/**
 * `'down'`: face down. `'up'`: face up during a turn. `'found'`: part of a
 * pair that was found, so face up for the rest of the game.
 */
export type Status = 'down' | 'up' | 'found'

export interface Card {
  /** Two cards with the same picture make a pair. pictures.ts draws them. */
  readonly picture: number
  readonly status: Status
}

/** The cards row by row, top left first, so a card is at `cards[row * size + col]`. */
export type Cards = readonly Card[]

/** One step of the keyboard cursor: `{ col: 1, row: 0 }` is one card to the right. */
export interface Move {
  readonly col: number
  readonly row: number
}

/** For each size, the fewest turns a game was won in, or null before the first win. */
export type BestScores = Readonly<Record<Size, number | null>>

export interface GameState {
  readonly size: Size
  readonly cards: Cards
  /** How many cards have been turned over in this game. */
  readonly flips: number
  readonly best: BestScores
  /** Whether this game was won with a new best score. */
  readonly isRecord: boolean
  /** Goes up with every new game, so the page can tell the cards apart from the last game's. */
  readonly deal: number
}

/** How long two cards stay face up before the turn ends, in milliseconds. */
export const PAIR_PAUSE = 800
export const MISS_PAUSE = 1100
