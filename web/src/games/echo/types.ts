/** The shapes of the game's data, and the numbers that define the game. */

/**
 * One of the four pads, by its number:
 *
 *     0  1
 *     2  3
 */
export type Pad = number

/** Pads in the order they light up or were pressed, first to last. */
export type Sequence = readonly Pad[]

export const PAD_COUNT = 4

/**
 * The part of its turn in the playback that a pad is lit: the first three
 * quarters. The last quarter is dark, so the same pad twice blinks twice.
 */
export const LIT_PART = 0.75

/** Seconds a pad stays lit after a press. */
export const FLASH_SECONDS = 0.22

/** Seconds of quiet before the playback starts in a new game. */
export const START_PAUSE = 0.7

/** Seconds between the last press of a round and the next playback. */
export const ROUND_PAUSE = 1

/**
 * - ready: waiting for Start. Pressing a pad only plays it.
 * - showing: the game plays the sequence, and presses don't count.
 * - repeating: the player presses the pads.
 * - paused: stopped. Going on plays the sequence again from its start.
 * - over: a wrong pad ended the game.
 */
export type Status = 'ready' | 'showing' | 'repeating' | 'paused' | 'over'

/** A pad lit by a press, for `seconds` more. */
export interface Flash {
  readonly pad: Pad
  readonly seconds: number
}

export interface GameState {
  /** The pads the game shows this round. Round 1 has one. */
  readonly sequence: Sequence
  /** The pads pressed this round. */
  readonly presses: Sequence
  readonly status: Status
  /**
   * While showing: the seconds since the playback began. Below 0 during the
   * pause before it.
   */
  readonly clock: number
  readonly flash: Flash | null
  /** The longest sequence repeated in this game. */
  readonly score: number
  readonly best: number
  /** Whether this game ended with a new best score. */
  readonly isRecord: boolean
  /** Counts every press, so two quick presses of one pad are two flashes. */
  readonly pressCount: number
  /** Counts the games played. */
  readonly game: number
}
