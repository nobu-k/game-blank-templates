/** Puts the functions in game.ts together into a game that can be played. */
import {
  bestAfter,
  canFlip,
  endTurn,
  isWon,
  makePairs,
  shuffle,
  turnsTaken,
} from './game.ts'
import type { BestScores, Card, Cards, GameState, Size } from './types.ts'

export type GameAction =
  | { type: 'flip'; index: number }
  | { type: 'endTurn' }
  | { type: 'new'; size: Size; cards: Cards }

/** A shuffled set of face-down pairs for a table of `size` × `size` cards. */
export function deal(size: Size, random: () => number = Math.random): Cards {
  return shuffle(makePairs((size * size) / 2), random).map((picture): Card => ({
    picture,
    status: 'down',
  }))
}

/** The cards turned over in the current turn. */
export function faceUpCards(cards: Cards): Card[] {
  return cards.filter((card) => card.status === 'up')
}

export function startGame(
  size: Size,
  cards: Cards,
  best: BestScores,
  dealNumber = 0,
): GameState {
  return { size, cards, flips: 0, best, isRecord: false, deal: dealNumber }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'flip': {
      if (!canFlip(state.cards, action.index)) return state
      const cards = state.cards.map((card, index): Card =>
        index === action.index ? { ...card, status: 'up' } : card,
      )
      return { ...state, cards, flips: state.flips + 1 }
    }

    case 'endTurn': {
      if (faceUpCards(state.cards).length < 2) return state
      const cards = endTurn(state.cards)
      if (!isWon(cards)) return { ...state, cards }

      const before = state.best[state.size]
      const best = bestAfter(before, turnsTaken(state.flips))
      return {
        ...state,
        cards,
        best: { ...state.best, [state.size]: best },
        isRecord: best !== before,
      }
    }

    case 'new':
      return startGame(action.size, action.cards, state.best, state.deal + 1)
  }
}
