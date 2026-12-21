/** Puts the functions in game.ts together into a game that can be played. */
import {
  dealerShouldHit,
  handValue,
  isBust,
  isNatural,
  newDeck,
  outcome,
  payout,
  shuffle,
} from './game.ts'
import { BETS, DEFAULT_BET, MIN_BET, START_CHIPS } from './types.ts'
import type { Card, GameState } from './types.ts'

export type GameAction =
  | { type: 'bet'; bet: number }
  /** `seed` shuffles the deck, so the reducer stays pure. */
  | { type: 'deal'; seed: number }
  | { type: 'hit' }
  | { type: 'stand' }
  /** The dealer's next card, which the page asks for after a pause. */
  | { type: 'dealerDraws' }
  | { type: 'new' }

/** Numbers from 0 up to 1 that look random, the same ones for the same seed. */
export function seededRandom(seed: number): () => number {
  let state = Math.floor(seed * 2 ** 32) >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32
  }
}

/** The highest bet you can pay, up to `bet`, or the lowest bet if you can pay none. */
export function affordableBet(bet: number, chips: number): number {
  const allowed = BETS.filter((each) => each <= Math.min(bet, chips))
  return allowed.at(-1) ?? MIN_BET
}

/** Whether you have too few chips left for another round. */
export function isOver(state: GameState): boolean {
  return state.phase === 'ready' && !(state.chips >= MIN_BET)
}

/** The dealer's cards you can see: the second one stays hidden during your turn. */
export function visibleDealerCards(state: GameState): Card[] {
  return state.phase === 'player' ? state.dealer.slice(0, 1) : [...state.dealer]
}

export function startGame(best: number, bet = DEFAULT_BET): GameState {
  return {
    chips: START_CHIPS,
    bet: affordableBet(bet, START_CHIPS),
    pickedBet: bet,
    deck: newDeck(),
    player: [],
    dealer: [],
    phase: 'ready',
    result: null,
    won: 0,
    peak: START_CHIPS,
    best,
    bestBefore: best,
    round: 0,
  }
}

/** Ends the round: works out who won and pays the bet. */
function settle(state: GameState): GameState {
  const result = outcome(state.player, state.dealer)
  const won = payout(state.bet, result)
  const chips = state.chips + won
  return {
    ...state,
    phase: 'ready',
    result,
    won,
    chips,
    bet: affordableBet(state.pickedBet, chips),
    peak: Math.max(state.peak, chips),
    best: Math.max(state.best, chips),
  }
}

/** You stand: the dealer turns over the hidden card and maybe draws. */
function dealerTurn(state: GameState): GameState {
  const next: GameState = { ...state, phase: 'dealer' }
  return dealerShouldHit(next.dealer) && next.deck.length > 0
    ? next
    : settle(next)
}

/** After each of your cards: a bust ends the round, and 21 can't get better. */
function afterPlayerCard(state: GameState): GameState {
  if (isBust(state.player)) return settle(state)
  if (handValue(state.player) === 21) return dealerTurn(state)
  return state
}

/** Starts a round with this deck: you, the dealer, you, then the dealer's hidden card. */
export function dealFrom(state: GameState, deck: readonly Card[]): GameState {
  const player: Card[] = []
  const dealer: Card[] = []
  let rest = deck
  for (const hand of [player, dealer, player, dealer]) {
    if (rest.length === 0) break
    hand.push(rest[0])
    rest = rest.slice(1)
  }
  const next: GameState = {
    ...state,
    deck: rest,
    player,
    dealer,
    phase: 'player',
    result: null,
    won: 0,
    round: state.round + 1,
  }
  // With a natural on either side, the round is over at once.
  if (isNatural(player) || isNatural(dealer)) return settle(next)
  return afterPlayerCard(next)
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'bet': {
      const isAllowed = BETS.some((bet) => bet === action.bet)
      if (state.phase !== 'ready' || !isAllowed || action.bet > state.chips) {
        return state
      }
      return { ...state, bet: action.bet, pickedBet: action.bet }
    }

    case 'deal':
      if (state.phase !== 'ready' || isOver(state)) return state
      return dealFrom(state, shuffle(newDeck(), seededRandom(action.seed)))

    case 'hit': {
      if (state.phase !== 'player' || state.deck.length === 0) return state
      const player = [...state.player, state.deck[0]]
      return afterPlayerCard({ ...state, player, deck: state.deck.slice(1) })
    }

    case 'stand':
      if (state.phase !== 'player') return state
      return dealerTurn(state)

    case 'dealerDraws': {
      if (state.phase !== 'dealer') return state
      if (state.deck.length === 0) return settle(state)
      const next: GameState = {
        ...state,
        dealer: [...state.dealer, state.deck[0]],
        deck: state.deck.slice(1),
      }
      return dealerShouldHit(next.dealer) && next.deck.length > 0
        ? next
        : settle(next)
    }

    case 'new':
      return { ...startGame(state.best, state.pickedBet), round: state.round + 1 }
  }
}
