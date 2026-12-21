/** The shapes of the game's data, and the numbers that define the game. */

/** Pits on each side of the board. */
export const PITS = 6

/** Stones in every pit at the start. */
export const START_STONES = 4

/** Green sits at the bottom and begins. With 1 player, you are green. */
export type Player = 'green' | 'purple'

export const PLAYERS: readonly Player[] = ['green', 'purple']

/**
 * How many stones lie in each pit and store, by number. Stones go round
 * counter-clockwise, so the numbers do too:
 *
 *         12  11  10   9   8   7      purple's pits
 *     13                           6
 *          0   1   2   3   4   5      green's pits
 *
 * 6 is green's store, on the right, and 13 is purple's, on the left.
 */
export type Board = readonly number[]

/** A board after sowing, and the pit or store where the last stone landed. */
export interface Sowing {
  readonly board: Board
  readonly last: number
}

/** One game in play. */
export interface GameState {
  readonly board: Board
  /** Whose turn it is. */
  readonly turn: Player
}

export const LEVELS = ['easy', 'medium'] as const
export type Level = (typeof LEVELS)[number]

/** 1: you play green against the computer. 2: two people take turns. */
export type Players = 1 | 2

export interface Options {
  readonly players: Players
  readonly level: Level
}

/** What one move did, for the line under the board. */
export interface Move {
  readonly player: Player
  /** The pit the stones came from. */
  readonly pit: number
  /** How many stones were sown. */
  readonly stones: number
  /** Where the last stone landed. */
  readonly last: number
  /** The player sows again. */
  readonly again: boolean
  /** Stones that a capture put in the player's store. */
  readonly captured: number
  /** Stones left in the pits that went to the stores when the game ended. */
  readonly swept: number
}

/**
 * One picture of a move being played: the stones are picked up, dropped one
 * at a time, captured, and at the end of the game swept into the stores.
 */
export interface Frame {
  readonly kind: 'pick' | 'drop' | 'capture' | 'sweep'
  readonly board: Board
  /** Where the hand is: the pit picked, or where the latest stone landed. */
  readonly hand: number
  /** Stones still in the hand. */
  readonly holding: number
  /** The pits that a capture or a sweep empties. */
  readonly taken: readonly number[]
}

/** What the page keeps track of: the options, the game, and how it got there. */
export interface Match extends Options {
  readonly game: GameState
  readonly lastMove: Move | null
  /** The pictures of the latest move, played one after the other. */
  readonly frames: readonly Frame[]
  /** The picture showing now. Once it reaches frames.length, the move is shown. */
  readonly frame: number
}
