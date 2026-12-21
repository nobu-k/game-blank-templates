import { describe, expect, it } from 'vitest'
import { readBest } from './best.ts'
import { handValue, newDeck } from './game.ts'
import {
  affordableBet,
  dealFrom,
  gameReducer,
  isOver,
  seededRandom,
  startGame,
  visibleDealerCards,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { cardsFrom, describeCards } from './testCards.ts'
import type { GameState } from './types.ts'

/** Plays the actions one after the other. */
const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

const hit: GameAction = { type: 'hit' }
const stand: GameAction = { type: 'stand' }
const dealerDraws: GameAction = { type: 'dealerDraws' }

/**
 * A round from a stacked deck. The deal goes you, dealer, you, dealer, so
 * 'K♠ 9♥ 7♦ 8♣' gives you K♠ 7♦ and the dealer 9♥ 8♣.
 */
const dealt = (deck: string, state = startGame(100)) =>
  dealFrom(state, cardsFrom(deck))

describe('seededRandom', () => {
  it('gives the same numbers for the same seed, all from 0 up to 1', () => {
    const a = seededRandom(0.25)
    const b = seededRandom(0.25)
    for (let i = 0; i < 100; i++) {
      const value = a()
      expect(value).toBe(b())
      expect(value).toBeGreaterThanOrEqual(0)
      expect(value).toBeLessThan(1)
    }
  })
})

describe('startGame', () => {
  it('starts with 100 chips, a full deck and no cards on the table', () => {
    const state = startGame(250)
    expect(state.chips).toBe(100)
    expect(state.bet).toBe(10)
    expect(state.deck).toHaveLength(52)
    expect(state.player).toEqual([])
    expect(state.dealer).toEqual([])
    expect(state.phase).toBe('ready')
    expect(state.result).toBeNull()
    expect(state.best).toBe(250)
  })
})

describe('the deal', () => {
  it('deals you, the dealer, you and the dealer, and hides the second card', () => {
    const state = dealt('K♠ 9♥ 7♦ 8♣ 2♠')
    expect(describeCards(state.player)).toBe('K♠ 7♦')
    expect(describeCards(state.dealer)).toBe('9♥ 8♣')
    expect(describeCards(state.deck)).toBe('2♠')
    expect(state.phase).toBe('player')
    expect(describeCards(visibleDealerCards(state))).toBe('9♥')
    expect(state.round).toBe(1)
  })

  it('shuffles a whole new deck every round', () => {
    const state = play(startGame(100), { type: 'deal', seed: 0.5 })
    const cards = [...state.player, ...state.dealer, ...state.deck]
    expect(cards).toHaveLength(52)
    expect(describeCards(cards)).not.toBe(describeCards(newDeck()))
    const again = play(startGame(100), { type: 'deal', seed: 0.5 })
    expect(describeCards(again.player)).toBe(describeCards(state.player))
  })

  it('ends the round at once with a natural, and pays it 3 to 2', () => {
    const state = dealt('A♠ 9♥ K♦ 8♣')
    expect(state.phase).toBe('ready')
    expect(state.result).toBe('natural')
    expect(state.won).toBe(15)
    expect(state.chips).toBe(115)
    expect(describeCards(visibleDealerCards(state))).toBe('9♥ 8♣')
  })

  it('ends the round at once when the dealer has a natural', () => {
    const state = dealt('K♠ A♥ 7♦ Q♣')
    expect(state.result).toBe('lose')
    expect(state.chips).toBe(90)
  })

  it('makes two naturals a push', () => {
    const state = dealt('A♠ A♥ K♦ Q♣')
    expect(state.result).toBe('push')
    expect(state.chips).toBe(100)
  })

  it('copes with a deck that runs out', () => {
    const state = dealt('K♠ 9♥')
    expect(describeCards(state.player)).toBe('K♠')
    expect(describeCards(state.dealer)).toBe('9♥')
    expect(play(state, hit)).toBe(state)
  })
})

describe('your turn', () => {
  it('draws a card when you hit', () => {
    const state = play(dealt('5♠ 9♥ 7♦ 8♣ 2♠ 3♥'), hit)
    expect(describeCards(state.player)).toBe('5♠ 7♦ 2♠')
    expect(describeCards(state.deck)).toBe('3♥')
    expect(state.phase).toBe('player')
  })

  it('ends the round when you bust, without the dealer playing', () => {
    const state = play(dealt('K♠ 6♥ 7♦ 8♣ 9♠ 3♥'), hit)
    expect(handValue(state.player)).toBe(26)
    expect(state.result).toBe('lose')
    expect(state.chips).toBe(90)
    expect(describeCards(state.dealer)).toBe('6♥ 8♣')
  })

  it('stands by itself at 21', () => {
    const state = play(dealt('K♠ 6♥ 7♦ 8♣ 4♠ 3♥'), hit)
    expect(handValue(state.player)).toBe(21)
    expect(state.phase).toBe('dealer')
  })

  it('ignores hit and stand outside your turn', () => {
    const state = startGame(100)
    expect(play(state, hit, stand, dealerDraws)).toBe(state)
  })
})

describe('the dealer’s turn', () => {
  it('draws one card at a time until 17 or more', () => {
    let state = play(dealt('K♠ 6♥ 9♦ 4♣ 2♠ 5♥ 3♦'), stand)
    expect(state.phase).toBe('dealer')
    expect(describeCards(state.dealer)).toBe('6♥ 4♣')
    state = play(state, dealerDraws)
    expect(describeCards(state.dealer)).toBe('6♥ 4♣ 2♠')
    expect(state.phase).toBe('dealer')
    state = play(state, dealerDraws)
    expect(describeCards(state.dealer)).toBe('6♥ 4♣ 2♠ 5♥')
    expect(handValue(state.dealer)).toBe(17)
    expect(state.phase).toBe('ready')
    expect(state.result).toBe('win')
    expect(state.chips).toBe(110)
  })

  it('stands at once on 17 or more', () => {
    const state = play(dealt('K♠ Q♥ 8♦ 7♣'), stand)
    expect(state.result).toBe('win')
    expect(describeCards(state.dealer)).toBe('Q♥ 7♣')
  })

  it('lets you win when the dealer busts', () => {
    const state = play(dealt('K♠ 6♥ 2♦ K♣ 9♠'), stand, dealerDraws)
    expect(handValue(state.dealer)).toBe(25)
    expect(state.result).toBe('win')
  })

  it('makes the same total a push', () => {
    const state = play(dealt('K♠ Q♥ 8♦ 8♣'), stand)
    expect(state.result).toBe('push')
    expect(state.chips).toBe(100)
  })
})

describe('bets and chips', () => {
  it('changes the bet only between rounds, and only to one you can pay', () => {
    const state = startGame(100)
    expect(play(state, { type: 'bet', bet: 25 }).bet).toBe(25)
    expect(play(state, { type: 'bet', bet: 7 }).bet).toBe(10)
    const playing = dealt('5♠ 9♥ 7♦ 8♣')
    expect(play(playing, { type: 'bet', bet: 25 }).bet).toBe(10)
    const poor = { ...state, chips: 12 }
    expect(play(poor, { type: 'bet', bet: 15 }).bet).toBe(10)
  })

  it('lowers the bet when you can no longer pay it, and raises it again when you can', () => {
    expect(affordableBet(25, 17)).toBe(15)
    expect(affordableBet(10, 100)).toBe(10)
    expect(affordableBet(10, 3)).toBe(5)
    const start = play({ ...startGame(100), chips: 40 }, { type: 'bet', bet: 25 })
    const lost = play(dealFrom(start, cardsFrom('K♠ Q♥ 8♦ 9♣')), stand)
    expect(lost.chips).toBe(15)
    expect(lost.bet).toBe(15)
    const won = dealt('A♠ 9♥ K♦ 8♣', lost)
    expect(won.chips).toBe(37)
    expect(won.bet).toBe(25)
  })

  it('keeps the most chips, in this game and in any game', () => {
    const won = dealt('A♠ 9♥ K♦ 8♣', startGame(110))
    expect(won.peak).toBe(115)
    expect(won.best).toBe(115)
    const lost = dealt('K♠ A♥ 7♦ Q♣', won)
    expect(lost.chips).toBe(105)
    expect(lost.peak).toBe(115)
    expect(lost.best).toBe(115)
  })

  it('ends the game when you can’t pay the lowest bet', () => {
    const start = play({ ...startGame(100), chips: 8 }, { type: 'bet', bet: 20 })
    expect(start.bet).toBe(10)
    const poor = play({ ...start, chips: 23 }, { type: 'bet', bet: 20 })
    const state = dealt('K♠ A♥ 7♦ Q♣', { ...poor, chips: 22 })
    expect(state.chips).toBe(2)
    expect(isOver(state)).toBe(true)
    expect(play(state, { type: 'deal', seed: 0.1 })).toBe(state)
    const next = play(state, { type: 'new' })
    expect(next.chips).toBe(100)
    expect(next.bet).toBe(20)
    expect(isOver(next)).toBe(false)
    expect(next.bestBefore).toBe(100)
  })

  it('plays whole games through until the chips run out', () => {
    const random = seededRandom(0.42)
    let state = startGame(100)
    let rounds = 0
    let games = 0
    while (games < 3 && rounds < 5000) {
      if (isOver(state)) {
        expect(state.chips).toBeLessThan(5)
        state = play(state, { type: 'new' })
        games++
        continue
      }
      state = play(state, { type: 'bet', bet: 25 }, { type: 'deal', seed: random() })
      rounds++
      // A simple player: hit below 17.
      while (state.phase === 'player') {
        state = play(state, handValue(state.player) < 17 ? hit : stand)
      }
      while (state.phase === 'dealer') state = play(state, dealerDraws)
      expect(state.phase).toBe('ready')
      expect(state.result).not.toBeNull()
      expect(handValue(state.dealer) >= 17 || handValue(state.player) > 21 || state.dealer.length === 2).toBe(true)
      expect(state.player.length + state.dealer.length + state.deck.length).toBe(52)
      expect(state.best).toBeGreaterThanOrEqual(state.peak)
    }
    expect(games).toBe(3)
  })
})

describe('readBest', () => {
  it('keeps a sensible stored number, and never goes below the starting chips', () => {
    expect(readBest(240)).toBe(240)
    expect(readBest(240.5)).toBe(240)
    expect(readBest(40)).toBe(100)
    expect(readBest('240')).toBe(100)
    expect(readBest(null)).toBe(100)
    expect(readBest(Number.NaN)).toBe(100)
  })
})
