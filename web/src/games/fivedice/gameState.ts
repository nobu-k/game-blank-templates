/** Puts the functions in game.ts together into a game that can be played. */
import { rollDice, scoreFor, totalScore } from './game.ts'
import {
  CATEGORIES,
  DICE_COUNT,
  ROLLS_PER_TURN,
  TURNS,
  UPPER,
} from './types.ts'
import type { Category, GameState, Kept, Sheet } from './types.ts'

export type GameAction =
  /** `seed` makes the dice random, so the reducer stays pure. */
  | { type: 'roll'; seed: number }
  /** Keeps a die for the next roll, or lets it roll again. */
  | { type: 'keep'; index: number }
  | { type: 'score'; category: Category }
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

const NONE_KEPT: Kept = Array.from({ length: DICE_COUNT }, () => false)

export function startGame(best: number, rollCount = 0): GameState {
  return {
    dice: Array.from({ length: DICE_COUNT }, () => 1),
    kept: NONE_KEPT,
    rolls: 0,
    sheet: {},
    last: null,
    best,
    bestBefore: best,
    rollCount,
    rolledAt: Array.from({ length: DICE_COUNT }, () => rollCount),
  }
}

export const isScored = (sheet: Sheet, category: Category) =>
  sheet[category] !== undefined

/** Whether every row of the sheet has a score, which ends the game. */
export const isOver = ({ sheet }: GameState) =>
  CATEGORIES.every((category) => isScored(sheet, category))

export const canRoll = (state: GameState) =>
  !isOver(state) && state.rolls < ROLLS_PER_TURN

/** Dice can be kept between the first roll and the last. */
export const canKeep = ({ rolls }: GameState) =>
  rolls > 0 && rolls < ROLLS_PER_TURN

export const canScore = (state: GameState, category: Category) =>
  state.rolls > 0 && !isScored(state.sheet, category)

/** The turn being played, from 1 to 13. */
export function turnNumber(sheet: Sheet): number {
  const scored = CATEGORIES.filter((category) => isScored(sheet, category))
  return Math.min(scored.length + 1, TURNS)
}

/** Ones to Sixes added up, to show how close the bonus is. */
export function upperSum(sheet: Sheet): number {
  return UPPER.reduce((sum, category) => sum + (sheet[category] ?? 0), 0)
}

/** Whether all of Ones to Sixes have a score. */
export const isUpperDone = (sheet: Sheet) =>
  UPPER.every((category) => isScored(sheet, category))

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'roll': {
      if (!canRoll(state)) return state
      const rollCount = state.rollCount + 1
      return {
        ...state,
        dice: rollDice(state.dice, state.kept, seededRandom(action.seed)),
        rolls: state.rolls + 1,
        rollCount,
        rolledAt: state.rolledAt.map((at, index) =>
          state.kept[index] ? at : rollCount,
        ),
      }
    }

    case 'keep': {
      if (!canKeep(state)) return state
      if (action.index < 0 || action.index >= state.dice.length) return state
      const kept = state.dice.map((_, index) =>
        index === action.index
          ? !state.kept[index]
          : Boolean(state.kept[index]),
      )
      return { ...state, kept }
    }

    case 'score': {
      if (!canScore(state, action.category)) return state
      const sheet = {
        ...state.sheet,
        [action.category]: scoreFor(action.category, state.dice),
      }
      const next: GameState = {
        ...state,
        sheet,
        rolls: 0,
        kept: NONE_KEPT,
        last: action.category,
      }
      if (!isOver(next)) return next
      // A step that isn't finished yet can give odd totals: NaN is never a best.
      const total = totalScore(sheet)
      return total > state.best ? { ...next, best: total } : next
    }

    case 'new':
      return startGame(state.best, state.rollCount)
  }
}
