import { describe, expect, it } from 'vitest'
import { readBestScores } from './bestScores.ts'
import { makePairs } from './game.ts'
import { deal, faceUpCards, gameReducer, startGame } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { cardsFrom, describeCards } from './testCards.ts'
import type { GameState } from './types.ts'

const noBest = { 4: null, 6: null }

const pictures = (state: GameState) =>
  state.cards.map((card) => card.picture).join(' ')

/** Plays the actions one after the other. */
const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

const flip = (index: number): GameAction => ({ type: 'flip', index })
const endTurn: GameAction = { type: 'endTurn' }

describe('deal', () => {
  it('lays out every picture twice, face down', () => {
    for (const size of [4, 6] as const) {
      const cards = deal(size)
      expect(cards).toHaveLength(size * size)
      expect(cards.map((card) => card.picture).sort((a, b) => a - b)).toEqual(
        makePairs((size * size) / 2),
      )
      expect(cards.every((card) => card.status === 'down')).toBe(true)
    }
  })

  it('shuffles the pairs', () => {
    const cards = deal(4, () => 0)
    expect(cards.map((card) => card.picture)).not.toEqual(makePairs(8))
  })
})

describe('gameReducer', () => {
  const start = startGame(
    4,
    cardsFrom('0 down, 1 down, 1 down, 0 down'),
    noBest,
  )

  it('turns over two cards and no more', () => {
    const state = play(start, flip(0), flip(0), flip(1), flip(2))
    expect(describeCards(state.cards)).toBe(
      describeCards(cardsFrom('0 up, 1 up, 1 down, 0 down')),
    )
    expect(state.flips).toBe(2)
  })

  it('keeps a pair and turns other cards back', () => {
    const missed = play(start, flip(0), flip(1), endTurn)
    expect(faceUpCards(missed.cards)).toEqual([])
    expect(missed.cards.every((card) => card.status === 'down')).toBe(true)

    const found = play(missed, flip(1), flip(2), endTurn)
    expect(found.cards.map((card) => card.status)).toEqual([
      'down',
      'found',
      'found',
      'down',
    ])
  })

  it('ignores the end of a turn while fewer than two cards are up', () => {
    const one = play(start, flip(0))
    expect(gameReducer(one, endTurn)).toBe(one)
  })

  it('records the best score when the last pair is found', () => {
    const won = play(
      start,
      flip(0),
      flip(1),
      endTurn,
      flip(0),
      flip(3),
      endTurn,
      flip(1),
      flip(2),
      endTurn,
    )
    expect(won.cards.every((card) => card.status === 'found')).toBe(true)
    expect(won.flips).toBe(6)
    expect(won.best).toEqual({ 4: 3, 6: null })
    expect(won.isRecord).toBe(true)

    const again = play(
      gameReducer(won, { type: 'new', size: 4, cards: start.cards }),
      flip(0),
      flip(1),
      endTurn,
      flip(0),
      flip(2),
      endTurn,
      flip(0),
      flip(3),
      endTurn,
      flip(1),
      flip(2),
      endTurn,
    )
    expect(again.best).toEqual({ 4: 3, 6: null })
    expect(again.isRecord).toBe(false)

    const better = play(
      gameReducer(won, { type: 'new', size: 4, cards: start.cards }),
      flip(0),
      flip(3),
      endTurn,
      flip(1),
      flip(2),
      endTurn,
    )
    expect(better.best).toEqual({ 4: 2, 6: null })
    expect(better.isRecord).toBe(true)
  })

  it('plays a whole shuffled game through', () => {
    let state = startGame(6, deal(6), noBest)
    const placesOf = (picture: number) =>
      state.cards.flatMap((card, index) =>
        card.picture === picture ? [index] : [],
      )

    // One miss, then every pair in turn.
    const miss = state.cards.findIndex(
      (card) => card.picture !== state.cards[0].picture,
    )
    state = play(state, flip(0), flip(miss), endTurn)
    for (let picture = 0; picture < 18; picture++) {
      const [first, second] = placesOf(picture)
      state = play(state, flip(first), flip(second), endTurn)
    }

    expect(state.cards.every((card) => card.status === 'found')).toBe(true)
    expect(state.flips).toBe(38)
    expect(state.best).toEqual({ 4: null, 6: 19 })
    expect(state.isRecord).toBe(true)
  })

  it('starts a new game without losing best scores', () => {
    const next = gameReducer(
      { ...start, best: { 4: 12, 6: null }, flips: 9 },
      { type: 'new', size: 6, cards: deal(6) },
    )
    expect(next.size).toBe(6)
    expect(next.flips).toBe(0)
    expect(next.best).toEqual({ 4: 12, 6: null })
    expect(next.deal).toBe(start.deal + 1)
    expect(pictures(next)).not.toBe(pictures(start))
  })
})

describe('readBestScores', () => {
  it('keeps sensible stored scores and drops the rest', () => {
    expect(readBestScores({ 4: 14, 6: 'x' })).toEqual({ 4: 14, 6: null })
    expect(readBestScores({ 4: -1, 6: 2.5 })).toEqual(noBest)
    expect(readBestScores(null)).toEqual(noBest)
    expect(readBestScores([3])).toEqual(noBest)
  })
})
