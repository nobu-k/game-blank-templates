import { describe, expect, it } from 'vitest'
import { readBest } from './best.ts'
import { describeList, describeSheet } from './describe.ts'
import { scoreFor, totalScore } from './game.ts'
import {
  canKeep,
  canRoll,
  gameReducer,
  isOver,
  seededRandom,
  startGame,
  turnNumber,
  upperSum,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { madeOf } from './made.ts'
import { CATEGORIES, LOWER, UPPER } from './types.ts'
import type { GameState } from './types.ts'

/** Plays the actions one after the other. */
const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

const roll = (seed = 0.5): GameAction => ({ type: 'roll', seed })
const keep = (index: number): GameAction => ({ type: 'keep', index })

/** A state in the middle of a turn, with these dice already rolled once. */
const rolled = (dice: number[], state = startGame(0)): GameState => ({
  ...state,
  dice,
  rolls: 1,
})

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
  it('starts with an empty sheet and the dice still in the cup', () => {
    const state = startGame(120)
    expect(state.sheet).toEqual({})
    expect(state.rolls).toBe(0)
    expect(state.kept).toEqual([false, false, false, false, false])
    expect(state.best).toBe(120)
    expect(state.bestBefore).toBe(120)
    expect(turnNumber(state.sheet)).toBe(1)
    expect(canRoll(state)).toBe(true)
    expect(canKeep(state)).toBe(false)
  })
})

describe('rolling', () => {
  it('rolls every die at the start of a turn, the same way for the same seed', () => {
    const first = play(startGame(0), roll(0.1))
    expect(first.rolls).toBe(1)
    expect(first.dice).toHaveLength(5)
    for (const die of first.dice) {
      expect(Number.isInteger(die) && die >= 1 && die <= 6).toBe(true)
    }
    expect(first.rolledAt).toEqual([1, 1, 1, 1, 1])
    expect(play(startGame(0), roll(0.1)).dice).toEqual(first.dice)
  })

  it('leaves kept dice alone and marks only the others as rolled', () => {
    const state = play(startGame(0), roll(0.1), keep(0), keep(3))
    expect(state.kept).toEqual([true, false, false, true, false])
    const next = play(state, roll(0.9))
    expect(next.dice[0]).toBe(state.dice[0])
    expect(next.dice[3]).toBe(state.dice[3])
    expect(next.rolledAt).toEqual([1, 2, 2, 1, 2])
  })

  it('allows three rolls a turn, and keeping only between them', () => {
    const state = play(startGame(0), roll(), roll(0.2), roll(0.3))
    expect(state.rolls).toBe(3)
    expect(canRoll(state)).toBe(false)
    expect(play(state, roll(0.4))).toBe(state)
    expect(play(state, keep(1))).toBe(state)
    expect(play(startGame(0), keep(1)).kept[1]).toBe(false)
  })

  it('lets a kept die go again, and ignores dice that don’t exist', () => {
    const state = play(startGame(0), roll(), keep(2), keep(2))
    expect(state.kept).toEqual([false, false, false, false, false])
    expect(play(state, keep(7))).toBe(state)
    expect(play(state, keep(-1))).toBe(state)
  })
})

describe('scoring', () => {
  it('needs a roll first, then writes the score and starts the next turn', () => {
    const fresh = startGame(0)
    expect(play(fresh, { type: 'score', category: 'chance' })).toBe(fresh)

    const state = play(
      { ...rolled([2, 5, 2, 5, 5]), kept: [true, false, true, false, false] },
      { type: 'score', category: 'fullHouse' },
    )
    expect(state.sheet).toEqual({ fullHouse: 25 })
    expect(state.rolls).toBe(0)
    expect(state.kept).toEqual([false, false, false, false, false])
    expect(state.last).toBe('fullHouse')
    expect(turnNumber(state.sheet)).toBe(2)
  })

  it('scores 0 in a row the dice don’t make, and never a row twice', () => {
    const state = play(rolled([1, 2, 3, 4, 6]), {
      type: 'score',
      category: 'fiveKind',
    })
    expect(state.sheet.fiveKind).toBe(0)
    const again = rolled([6, 6, 6, 6, 6], state)
    expect(play(again, { type: 'score', category: 'fiveKind' })).toBe(again)
  })

  it('ends the game when the sheet is full, and keeps the best total', () => {
    const almost = rolled([6, 6, 6, 6, 6], {
      ...startGame(100),
      sheet: Object.fromEntries(
        CATEGORIES.filter((category) => category !== 'fiveKind').map(
          (category) => [category, 10],
        ),
      ),
    })
    expect(isOver(almost)).toBe(false)
    const over = play(almost, { type: 'score', category: 'fiveKind' })
    expect(isOver(over)).toBe(true)
    expect(totalScore(over.sheet)).toBe(120 + 50)
    expect(over.best).toBe(170)
    expect(over.bestBefore).toBe(100)
    expect(canRoll(over)).toBe(false)
    expect(play(over, roll())).toBe(over)

    const next = play(over, { type: 'new' })
    expect(next.sheet).toEqual({})
    expect(next.best).toBe(170)
    expect(next.bestBefore).toBe(170)
    expect(next.rollCount).toBe(over.rollCount)
  })

  it('keeps a higher best score', () => {
    const almost = rolled([1, 1, 1, 1, 2], {
      ...startGame(500),
      sheet: Object.fromEntries(
        CATEGORIES.filter((category) => category !== 'chance').map(
          (category) => [category, 0],
        ),
      ),
    })
    const over = play(almost, { type: 'score', category: 'chance' })
    expect(isOver(over)).toBe(true)
    expect(over.best).toBe(500)
  })
})

describe('whole games', () => {
  it('plays random games through, writing exactly what scoreFor gives', () => {
    const random = seededRandom(0.42)
    for (let game = 0; game < 20; game++) {
      let state = startGame(0)
      for (let turn = 1; turn <= 13; turn++) {
        expect(turnNumber(state.sheet)).toBe(turn)
        state = play(state, roll(random()))
        // Keep the sixes, and roll the rest twice more.
        state.dice.forEach((die, index) => {
          if (die === 6) state = play(state, keep(index))
        })
        state = play(state, roll(random()), roll(random()))
        const open = CATEGORIES.filter(
          (each) => state.sheet[each] === undefined,
        )
        const category = open[Math.floor(random() * open.length)]
        const expected = scoreFor(category, state.dice)
        state = play(state, { type: 'score', category })
        expect(state.sheet[category]).toBe(expected)
      }
      expect(isOver(state)).toBe(true)
      const sum = CATEGORIES.reduce(
        (total, each) => total + (state.sheet[each] ?? 0),
        0,
      )
      const bonus = upperSum(state.sheet) >= 63 ? 35 : 0
      expect(totalScore(state.sheet)).toBe(sum + bonus)
    }
  })
})

describe('madeOf', () => {
  it('names every combination the dice make, in sheet order', () => {
    expect(madeOf([3, 3, 3, 3, 3])).toEqual([
      'Three of a kind',
      'Four of a kind',
      'Five of a kind',
    ])
    expect(madeOf([2, 5, 2, 5, 5])).toEqual(['Three of a kind', 'Full house'])
    expect(madeOf([6, 2, 5, 3, 4])).toEqual([
      'Small straight',
      'Large straight',
    ])
    expect(madeOf([1, 1, 3, 4, 6])).toEqual([])
  })
})

describe('upperSum', () => {
  it('adds up Ones to Sixes only', () => {
    expect(upperSum({})).toBe(0)
    expect(upperSum({ twos: 6, sixes: 24, chance: 30 })).toBe(30)
  })
})

describe('describe', () => {
  it('writes lists and sheets the way the checks show them', () => {
    expect(describeList([3, 1, 3])).toBe('[3, 1, 3]')
    expect(describeList([true, false])).toBe('[true, false]')
    expect(describeSheet({})).toBe('nothing scored yet: {}')
    expect(describeSheet({ chance: 22, ones: 3 })).toBe('ones: 3\nchance: 22')
  })

  it('knows every category in sheet order', () => {
    expect(CATEGORIES).toEqual([...UPPER, ...LOWER])
    expect(CATEGORIES).toHaveLength(13)
  })
})

describe('readBest', () => {
  it('keeps a sensible stored number, or starts at 0', () => {
    expect(readBest(240)).toBe(240)
    expect(readBest(240.5)).toBe(240)
    expect(readBest(-3)).toBe(0)
    expect(readBest('240')).toBe(0)
    expect(readBest(null)).toBe(0)
    expect(readBest(Number.NaN)).toBe(0)
  })
})
