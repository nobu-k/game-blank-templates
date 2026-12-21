/** The shapes of the game's data, and the numbers that define the game. */

/** Wrong letters before the game is lost: one balloon for each. */
export const CHANCES = 7

/** Every letter there is to guess, in the order of the keys on the page. */
export const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'

/** What `maskedWord` shows in place of a letter that isn't found yet. */
export const BLANK = '_'

/** A word to guess, and its clue. */
export interface Entry {
  /** In capital letters, such as `'BANANA'`. */
  readonly word: string
  /** What kind of thing it is, such as `'Food'`. */
  readonly category: string
}

/** How the key for a letter looks: not tried yet, in the word, or not in it. */
export type LetterState = 'unused' | 'right' | 'wrong'

export interface Streak {
  /** Games won in a row, up to now. */
  readonly current: number
  /** The longest streak so far. */
  readonly best: number
}

export type Status = 'playing' | 'won' | 'lost'

/** What the line under the board talks about: the last thing that happened. */
export type News =
  | { readonly kind: 'start' }
  /** A new word was asked for in the middle of a streak. */
  | { readonly kind: 'skipped' }
  | { readonly kind: 'right' | 'wrong' | 'again'; readonly letter: string }

export interface GameState {
  readonly entry: Entry
  /** Every letter guessed in this game, oldest first. */
  readonly guessed: readonly string[]
  readonly status: Status
  readonly streak: Streak
  /** Whether this game's win made a new best streak. */
  readonly isRecord: boolean
  readonly news: News
  /** Goes up with every new game, so the page can start its pictures afresh. */
  readonly round: number
}
