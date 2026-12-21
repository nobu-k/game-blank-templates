/** Puts the functions in game.ts together into a game that can be played. */
import {
  addPeg,
  answer,
  isComplete,
  isSolved,
  randomCode,
  removePeg,
} from './game.ts'
import { CODE_LENGTH, COLORS, MAX_GUESSES } from './types.ts'
import type { Code, GameState } from './types.ts'

export type GameAction =
  | { type: 'add'; color: number }
  | { type: 'remove' }
  | { type: 'check' }
  | { type: 'giveUp' }
  | { type: 'new'; code: Code }

/** A hidden code for a new game. */
export function newCode(random: () => number = Math.random): Code {
  return randomCode(CODE_LENGTH, COLORS, random)
}

export function startGame(
  code: Code,
  best: number | null,
  round = 0,
): GameState {
  return {
    code,
    history: [],
    guess: [],
    status: 'playing',
    best,
    isRecord: false,
    round,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  if (action.type === 'new') {
    return startGame(action.code, state.best, state.round + 1)
  }
  if (state.status !== 'playing') return state

  switch (action.type) {
    case 'add':
      return { ...state, guess: addPeg(state.guess, action.color) }

    case 'remove':
      return { ...state, guess: removePeg(state.guess) }

    case 'check': {
      if (!isComplete(state.guess)) return state
      const turn = {
        guess: state.guess,
        answer: answer(state.code, state.guess),
      }
      const history = [...state.history, turn]
      if (isSolved(turn.answer)) {
        const guesses = history.length
        const isRecord = state.best === null || guesses < state.best
        return {
          ...state,
          history,
          guess: [],
          status: 'won',
          best: isRecord ? guesses : state.best,
          isRecord,
        }
      }
      const status = history.length >= MAX_GUESSES ? 'lost' : 'playing'
      return { ...state, history, guess: [], status }
    }

    case 'giveUp':
      return { ...state, status: 'gaveUp' }
  }
}
