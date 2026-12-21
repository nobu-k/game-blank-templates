import { describe, expect, it } from 'vitest'
import { gameReducer, newEntry, startGame } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { readStreak } from './saved.ts'
import { CHANCES } from './types.ts'
import type { Entry, GameState } from './types.ts'
import { WORDS } from './words.ts'

const banana: Entry = { word: 'BANANA', category: 'Food' }
const noStreak = { current: 0, best: 0 }

/** Plays the actions one after the other. */
function play(state: GameState, ...actions: GameAction[]): GameState {
  return actions.reduce(gameReducer, state)
}

/** The actions that click the letters of `letters` one by one. */
const clicking = (letters: string): GameAction[] =>
  [...letters].map((letter) => ({ type: 'guess', letter }))

describe('the words', () => {
  it('are a few hundred, each once, in capitals, with a clue', () => {
    expect(WORDS.length).toBeGreaterThan(300)
    const words = WORDS.map((entry) => entry.word)
    expect(new Set(words).size).toBe(words.length)
    for (const { word, category } of WORDS) {
      expect(word).toMatch(/^[A-Z]{3,10}$/)
      expect(category).not.toBe('')
    }
    expect(new Set(WORDS.map((entry) => entry.category)).size).toBeGreaterThan(
      8,
    )
  })

  it('start with BANANA, which learners get until they write pickWord', () => {
    expect(WORDS[0]).toEqual(banana)
  })

  it('are all picked now and then', () => {
    expect(newEntry(() => 0)).toBe(WORDS[0])
    expect(newEntry(() => 0.999999)).toBe(WORDS.at(-1))
  })
})

describe('gameReducer', () => {
  it('shows right and wrong letters, and ignores a letter tried before', () => {
    const start = startGame(banana, noStreak)
    const right = play(start, ...clicking('A'))
    expect(right.guessed).toEqual(['A'])
    expect(right.news).toEqual({ kind: 'right', letter: 'A' })

    const wrong = play(right, ...clicking('E'))
    expect(wrong.guessed).toEqual(['A', 'E'])
    expect(wrong.news).toEqual({ kind: 'wrong', letter: 'E' })

    const again = play(wrong, ...clicking('E'))
    expect(again.guessed).toEqual(['A', 'E'])
    expect(again.news).toEqual({ kind: 'again', letter: 'E' })
  })

  it('takes letters from the keyboard, and nothing else', () => {
    const start = startGame(banana, noStreak)
    const typed = play(
      start,
      { type: 'key', key: 'n' },
      { type: 'key', key: 'Shift' },
      { type: 'key', key: 'B' },
      { type: 'key', key: 'Enter' },
      { type: 'key', key: '5' },
    )
    expect(typed.guessed).toEqual(['N', 'B'])
    expect(play(start, { type: 'key', key: 'Tab' })).toBe(start)
  })

  it('wins once every letter is found, and counts the streak', () => {
    const won = play(
      startGame(banana, { current: 2, best: 2 }),
      ...clicking('XBNA'),
    )
    expect(won.status).toBe('won')
    expect(won.streak).toEqual({ current: 3, best: 3 })
    expect(won.isRecord).toBe(true)

    const notBest = play(
      startGame(banana, { current: 0, best: 4 }),
      ...clicking('BAN'),
    )
    expect(notBest.streak).toEqual({ current: 1, best: 4 })
    expect(notBest.isRecord).toBe(false)
  })

  it(`loses after ${CHANCES} wrong letters, and ends the streak`, () => {
    const start = startGame(banana, { current: 3, best: 5 })
    const almost = play(start, ...clicking('AQWERTY'))
    expect(almost.status).toBe('playing')
    const lost = play(almost, ...clicking('U'))
    expect(lost.status).toBe('lost')
    expect(lost.streak).toEqual({ current: 0, best: 5 })
    expect(lost.isRecord).toBe(false)
  })

  it('ignores letters once the game is over', () => {
    const won = play(startGame(banana, noStreak), ...clicking('BAN'))
    expect(play(won, ...clicking('Z'), { type: 'key', key: 'q' })).toBe(won)
  })

  it('starts a new game with a new word and round, and keeps the streak', () => {
    const won = play(startGame(banana, noStreak), ...clicking('BAN'))
    const next = play(won, { type: 'new', random: 0.5 })
    expect(next).toEqual({
      ...startGame(newEntry(() => 0.5), { current: 1, best: 1 }),
      round: 1,
    })
  })

  it('ends the streak when a new word is asked for halfway', () => {
    const start = startGame(banana, { current: 2, best: 6 })
    const fresh = play(start, { type: 'new', random: 0 })
    expect(fresh.streak).toEqual({ current: 2, best: 6 })
    expect(fresh.news).toEqual({ kind: 'start' })

    const halfway = play(start, ...clicking('A'), { type: 'new', random: 0 })
    expect(halfway.streak).toEqual({ current: 0, best: 6 })
    expect(halfway.news).toEqual({ kind: 'skipped' })
  })
})

describe('readStreak', () => {
  it('keeps only sensible counts', () => {
    expect(readStreak({ current: 2, best: 5 })).toEqual({ current: 2, best: 5 })
    expect(readStreak({ current: 7, best: 5 })).toEqual({ current: 7, best: 7 })
    expect(readStreak(null)).toEqual(noStreak)
    expect(readStreak(3)).toEqual(noStreak)
    expect(readStreak({ current: -1, best: 2.5 })).toEqual(noStreak)
    expect(readStreak({ current: '2', best: 4 })).toEqual({
      current: 0,
      best: 4,
    })
  })
})
