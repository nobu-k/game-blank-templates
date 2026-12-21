/** Puts the functions in game.ts together into a game that can be played. */
import {
  hitsItself,
  hitsWall,
  moveOrGrow,
  randomFreeCell,
  sameCell,
  speedFor,
  turn,
} from './game.ts'
import { MAX_TURNS, START_DIRECTION, START_SNAKE } from './types.ts'
import type { Direction, Ending, GameState } from './types.ts'

export type GameAction =
  /** Time passes. `random` is where new food appears, from 0 up to 1. */
  | { type: 'tick'; seconds: number; random: number }
  | { type: 'steer'; direction: Direction }
  /** Pauses a moving snake, and starts or resumes one that stands still. */
  | { type: 'togglePause' }
  /** Pauses a moving snake, for when the page goes out of sight. */
  | { type: 'pause' }
  | { type: 'new'; random: number }

export function startGame(
  best: number,
  random: () => number = Math.random,
  round = 0,
): GameState {
  return {
    snake: START_SNAKE,
    direction: START_DIRECTION,
    turns: [],
    food: randomFreeCell(START_SNAKE, random),
    score: 0,
    best,
    status: 'ready',
    wait: 0,
    isRecord: false,
    round,
  }
}

/** Seconds between two moves of the snake. */
export function moveSeconds(state: GameState): number {
  return 1 / speedFor(state.snake.length)
}

/** The way the snake faces: where it goes next, as far as anyone knows. */
export function facing(state: GameState): Direction {
  return state.turns.at(-1) ?? state.direction
}

/**
 * Lines up a turn for a coming move, so quick presses all count, one move
 * each. Also starts a game that waits for its first key, or resumes one.
 */
export function steer(state: GameState, requested: Direction): GameState {
  if (state.status === 'over') return state
  const last = facing(state)
  const next = turn(last, requested)
  const turns =
    next !== last && state.turns.length < MAX_TURNS
      ? [...state.turns, next]
      : state.turns
  if (turns === state.turns && state.status === 'playing') return state
  return { ...state, turns, status: 'playing' }
}

function endGame(state: GameState, ending: Ending): GameState {
  const isRecord = state.score > state.best
  return {
    ...state,
    status: 'over',
    ending,
    isRecord,
    best: isRecord ? state.score : state.best,
  }
}

/** The game `seconds` later. The snake moves at most once per call. */
export function advance(
  state: GameState,
  seconds: number,
  random: () => number = Math.random,
): GameState {
  if (state.status !== 'playing' || !state.food) return state
  const wait = state.wait + seconds
  const interval = moveSeconds(state)
  if (!(wait >= interval)) return { ...state, wait }

  const [direction = state.direction, ...turns] = state.turns
  const snake = moveOrGrow(state.snake, direction, state.food)
  const head = snake[0]
  // The snake stays where it was, looking at what it ran into.
  if (hitsWall(head)) return endGame({ ...state, direction, turns: [] }, 'wall')
  if (hitsItself(snake)) {
    return endGame({ ...state, direction, turns: [] }, 'self')
  }

  const ate = sameCell(head, state.food)
  const food = ate ? randomFreeCell(snake, random) : state.food
  const moved: GameState = {
    ...state,
    snake,
    direction,
    turns,
    food,
    score: ate ? state.score + 1 : state.score,
    wait: wait - interval,
  }
  return food ? moved : endGame(moved, 'full')
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'tick':
      return advance(state, action.seconds, () => action.random)

    case 'steer':
      return steer(state, action.direction)

    case 'togglePause':
      if (state.status === 'playing') return { ...state, status: 'paused' }
      if (state.status === 'over') return state
      return { ...state, status: 'playing' }

    case 'pause':
      return state.status === 'playing' ? { ...state, status: 'paused' } : state

    case 'new':
      return startGame(state.best, () => action.random, state.round + 1)
  }
}
