/** The shapes of the game's data, and the numbers that define the game. */

export const SUITS = ['spades', 'hearts', 'diamonds', 'clubs'] as const
export type Suit = (typeof SUITS)[number]

/**
 * A playing card. `rank` is 1 for an ace, 2 to 10 for the number cards, and
 * 11, 12 and 13 for a jack, a queen and a king.
 */
export interface Card {
  readonly rank: number
  readonly suit: Suit
}

/** The cards of you or the dealer, in the order they were dealt. */
export type Hand = readonly Card[]

/**
 * How a round ended for you. 'natural' is a win with twenty-one in your first
 * two cards, which pays more than a plain 'win'. 'push' is a tie.
 */
export type Outcome = 'natural' | 'win' | 'push' | 'lose'

/**
 * - 'ready': waiting for a deal, before the first round or after one ended.
 * - 'player': your turn: hit or stand.
 * - 'dealer': the dealer's turn: drawing one card at a time.
 */
export type Phase = 'ready' | 'player' | 'dealer'

export interface GameState {
  readonly chips: number
  /** What the next or current round is played for. */
  readonly bet: number
  /** The bet you picked. `bet` goes down to what you can pay, and back up when you can. */
  readonly pickedBet: number
  /** The cards still to deal, the top card first. */
  readonly deck: readonly Card[]
  readonly player: Hand
  readonly dealer: Hand
  readonly phase: Phase
  /** How the last round ended, or null before the first one and during a round. */
  readonly result: Outcome | null
  /** The chips the last round won, or lost when below 0. */
  readonly won: number
  /** The most chips in this game. */
  readonly peak: number
  /** The most chips in any game, which the page saves. */
  readonly best: number
  /** `best` when this game started, to tell whether it set a new one. */
  readonly bestBefore: number
  /** Goes up with every deal, so the page can tell this round's cards from the last one's. */
  readonly round: number
}

export const START_CHIPS = 100
export const BETS = [5, 10, 15, 20, 25] as const
export const MIN_BET = BETS[0]
export const DEFAULT_BET = 10

/** How long the dealer waits before each card, in milliseconds. */
export const DEALER_PAUSE = 750
/** The time between two cards of the deal, in milliseconds. */
export const DEAL_GAP = 170
