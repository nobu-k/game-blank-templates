/** Puts the functions in game.ts together into a game that can be played. */
import {
  addGuess,
  isMiss,
  isWon,
  letterForKey,
  missesLeft,
  pickWord,
  streakAfter,
} from './game.ts'
import { CHANCES } from './types.ts'
import type { Entry, GameState, News, Streak } from './types.ts'
import { WORDS } from './words.ts'

export type GameAction =
  /** A key on the page was clicked or tapped. */
  | { type: 'guess'; letter: string }
  /** A key on the keyboard was pressed, such as `'a'` or `'Enter'`. */
  | { type: 'key'; key: string }
  /** `random` is a number from Math.random(), to pick the word with. */
  | { type: 'new'; random: number }

/** A word for a new game. */
export function newEntry(random: () => number = Math.random): Entry {
  return pickWord(WORDS, random)
}

export function startGame(
  entry: Entry,
  streak: Streak,
  round = 0,
  news: News = { kind: 'start' },
): GameState {
  return {
    entry,
    guessed: [],
    status: 'playing',
    streak,
    isRecord: false,
    news,
    round,
  }
}

function guess(state: GameState, letter: string): GameState {
  if (state.status !== 'playing') return state
  const guessed = addGuess(state.guessed, letter)
  if (guessed.length === state.guessed.length) {
    return { ...state, news: { kind: 'again', letter } }
  }

  const { word } = state.entry
  const news: News = { kind: isMiss(word, letter) ? 'wrong' : 'right', letter }
  const won = isWon(word, guessed)
  const lost = !won && missesLeft(word, guessed, CHANCES) <= 0
  if (!won && !lost) return { ...state, guessed, news }

  const streak = streakAfter(state.streak, won)
  return {
    ...state,
    guessed,
    news,
    status: won ? 'won' : 'lost',
    streak,
    isRecord: won && streak.best > state.streak.best,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'guess':
      return guess(state, action.letter)

    case 'key': {
      const letter = letterForKey(action.key)
      return typeof letter === 'string' && letter !== ''
        ? guess(state, letter)
        : state
    }

    case 'new': {
      // Leaving a word halfway counts as not finding it.
      const leftHalfway = state.status === 'playing' && state.guessed.length > 0
      const streak = leftHalfway
        ? streakAfter(state.streak, false)
        : state.streak
      const news: News =
        leftHalfway && state.streak.current > 0
          ? { kind: 'skipped' }
          : { kind: 'start' }
      return startGame(
        newEntry(() => action.random),
        streak,
        state.round + 1,
        news,
      )
    }
  }
}
