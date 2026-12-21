import { describe, expect, it } from 'vitest'
import { allCodes, answer, stillPossible } from './game.ts'
import { gameReducer, newCode, startGame } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { readBest } from './saved.ts'
import { CODE_LENGTH, COLORS, MAX_GUESSES } from './types.ts'
import type { Code, GameState } from './types.ts'

const code: Code = [0, 4, 5, 2]

/** Plays the actions one after the other. */
function play(state: GameState, ...actions: GameAction[]): GameState {
  return actions.reduce(gameReducer, state)
}

/** The actions that type in a guess and check it. */
const guessing = (guess: Code): GameAction[] => [
  ...guess.map((color): GameAction => ({ type: 'add', color })),
  { type: 'check' },
]

describe('newCode', () => {
  it('makes codes of four pegs in the six colors', () => {
    const codes = Array.from({ length: 200 }, () => newCode())
    expect(codes.every((each) => each.length === CODE_LENGTH)).toBe(true)
    expect(new Set(codes.flat())).toEqual(new Set([0, 1, 2, 3, 4, 5]))
  })
})

describe('gameReducer', () => {
  it('adds pegs up to four and takes the last one back', () => {
    const start = startGame(code, null)
    const typed = play(
      start,
      ...[1, 2, 3, 4, 5].map((color): GameAction => ({ type: 'add', color })),
    )
    expect(typed.guess).toEqual([1, 2, 3, 4])
    expect(play(typed, { type: 'remove' }).guess).toEqual([1, 2, 3])
    expect(play(start, { type: 'remove' }).guess).toEqual([])
  })

  it('checks only a full guess', () => {
    const start = startGame(code, null)
    const half = play(start, { type: 'add', color: 1 }, { type: 'check' })
    expect(half.history).toEqual([])
    expect(half.guess).toEqual([1])
  })

  it('answers a guess and starts the next one', () => {
    const next = play(startGame(code, null), ...guessing([0, 2, 2, 1]))
    expect(next.history).toEqual([
      { guess: [0, 2, 2, 1], answer: { rightPlace: 1, wrongPlace: 1 } },
    ])
    expect(next.guess).toEqual([])
    expect(next.status).toBe('playing')
  })

  it('wins with the code and records the fewest guesses', () => {
    const start = startGame(code, null)
    const won = play(start, ...guessing([3, 0, 5, 2]), ...guessing(code))
    expect(won.status).toBe('won')
    expect(won.best).toBe(2)
    expect(won.isRecord).toBe(true)

    const slower = play(startGame(code, 1), ...guessing(code))
    expect(slower.best).toBe(1)
    expect(slower.isRecord).toBe(false)

    const faster = play(startGame(code, 5), ...guessing(code))
    expect(faster.best).toBe(1)
    expect(faster.isRecord).toBe(true)
  })

  it('loses after ten wrong guesses', () => {
    const wrong = Array.from({ length: MAX_GUESSES }, () =>
      guessing([1, 1, 1, 1]),
    ).flat()
    const almost = play(startGame(code, 3), ...wrong.slice(0, -5))
    expect(almost.status).toBe('playing')
    const lost = play(almost, ...wrong.slice(-5))
    expect(lost.status).toBe('lost')
    expect(lost.history).toHaveLength(MAX_GUESSES)
    expect(lost.best).toBe(3)
  })

  it('ignores the pegs and the board once the game is over', () => {
    const gaveUp = play(
      startGame(code, null),
      { type: 'add', color: 3 },
      { type: 'giveUp' },
    )
    expect(gaveUp.status).toBe('gaveUp')
    expect(
      play(
        gaveUp,
        { type: 'add', color: 1 },
        { type: 'remove' },
        ...guessing(code),
      ),
    ).toBe(gaveUp)
  })

  it('starts a new game with a new round and the same best', () => {
    const won = play(startGame(code, null), ...guessing(code))
    const next = play(won, { type: 'new', code: [1, 1, 2, 2] })
    expect(next).toEqual({ ...startGame([1, 1, 2, 2], 1), round: 1 })
  })
})

describe('the possible codes', () => {
  it('always include the code, and guessing the first of them wins in time', () => {
    const codes = allCodes(CODE_LENGTH, COLORS)
    for (let game = 0; game < 50; game++) {
      let state = startGame(newCode(), null)
      while (state.status === 'playing') {
        const possible = stillPossible(codes, state.history)
        expect(possible).toContainEqual(state.code)
        state = play(state, ...guessing(possible[0]))
      }
      expect(state.status).toBe('won')
    }
  })

  it('are only the code once it is cracked', () => {
    const history = [{ guess: code, answer: answer(code, code) }]
    expect(stillPossible(allCodes(CODE_LENGTH, COLORS), history)).toEqual([
      code,
    ])
  })
})

describe('readBest', () => {
  it('keeps only a sensible number of guesses', () => {
    expect(readBest(4)).toBe(4)
    expect(readBest(null)).toBe(null)
    expect(readBest(0)).toBe(null)
    expect(readBest(2.5)).toBe(null)
    expect(readBest(MAX_GUESSES + 1)).toBe(null)
    expect(readBest('3')).toBe(null)
  })
})
