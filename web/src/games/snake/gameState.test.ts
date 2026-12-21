import { describe, expect, it } from 'vitest'
import { sameCell } from './game.ts'
import { advance, gameReducer, startGame, steer } from './gameState.ts'
import { COLS, ROWS, START_SNAKE } from './types.ts'
import type { Cell, GameState } from './types.ts'

/** Enough seconds for one move at any speed. */
const LONG = 1

function playing(changes: Partial<GameState> = {}): GameState {
  return { ...startGame(0, () => 0), status: 'playing', ...changes }
}

/** Advances move by move, `count` times. */
function moves(state: GameState, count: number): GameState {
  for (let i = 0; i < count; i++) state = advance(state, LONG, () => 0)
  return state
}

const isOnSnake = (state: GameState, cell: Cell) =>
  state.snake.some((part) => sameCell(part, cell))

describe('startGame', () => {
  it('waits for the first key, with the food off the snake', () => {
    for (const random of [0, 0.25, 0.5, 0.999]) {
      const state = startGame(7, () => random)
      expect(state.status).toBe('ready')
      expect(state.best).toBe(7)
      expect(state.snake).toEqual(START_SNAKE)
      expect(isOnSnake(state, state.food!)).toBe(false)
    }
  })
})

describe('advance', () => {
  it('moves only once enough time has passed', () => {
    const start = playing({ food: { col: 0, row: 0 } })
    const waiting = advance(start, 0.1)
    expect(waiting.snake).toBe(start.snake)
    const moved = advance(waiting, 0.1)
    expect(moved.snake[0]).toEqual({ col: 6, row: 7 })
    expect(moved.wait).toBeCloseTo(0)
  })

  it('moves at most one cell at a time, however long the wait', () => {
    const moved = advance(playing({ food: { col: 0, row: 0 } }), 10)
    expect(moved.snake[0]).toEqual({ col: 6, row: 7 })
  })

  it('does nothing unless the game is being played', () => {
    for (const status of ['ready', 'paused', 'over'] as const) {
      const state = playing({ status })
      expect(advance(state, LONG)).toBe(state)
    }
  })

  it('eats: the snake grows, scores and new food appears off the snake', () => {
    const state = advance(playing({ food: { col: 6, row: 7 } }), LONG, () => 0)
    expect(state.snake).toHaveLength(4)
    expect(state.score).toBe(1)
    expect(state.food).toEqual({ col: 0, row: 0 })
    expect(isOnSnake(state, state.food!)).toBe(false)
  })

  it('ends at the wall, with the snake facing it where it was', () => {
    const before = moves(playing({ food: { col: 0, row: 0 } }), COLS - 6)
    expect(before.snake[0]).toEqual({ col: COLS - 1, row: 7 })
    const after = advance(before, LONG)
    expect(after.status).toBe('over')
    expect(after.ending).toBe('wall')
    expect(after.snake).toBe(before.snake)
  })

  it('ends when the snake runs into itself', () => {
    const state = playing({
      snake: [
        { col: 5, row: 5 },
        { col: 4, row: 5 },
        { col: 4, row: 6 },
        { col: 5, row: 6 },
        { col: 6, row: 6 },
        { col: 7, row: 6 },
      ],
      direction: 'right',
      turns: ['down'],
      food: { col: 0, row: 0 },
    })
    const over = advance(state, LONG)
    expect(over.status).toBe('over')
    expect(over.ending).toBe('self')
  })

  it('keeps the best score, and marks a new one', () => {
    // A snake about to leave the board at the top
    const crash = (score: number) =>
      advance(
        playing({ score, best: 5, snake: [{ col: 0, row: 0 }], direction: 'up' }),
        LONG,
      )
    expect([crash(3).best, crash(3).isRecord]).toEqual([5, false])
    expect([crash(8).best, crash(8).isRecord]).toEqual([8, true])
  })

  it('ends with a win when the snake fills the board', () => {
    // Every cell, row by row, with every other row backwards.
    const path = Array.from({ length: ROWS }, (_, row) =>
      Array.from({ length: COLS }, (_, i) => ({
        col: row % 2 ? COLS - 1 - i : i,
        row,
      })),
    ).flat()
    const food = path.at(-1)!
    const snake = path.slice(0, -1).reverse()
    const state = advance(playing({ snake, food, direction: 'right' }), LONG)
    expect(state.snake).toHaveLength(COLS * ROWS)
    expect(state.food).toBeUndefined()
    expect(state.status).toBe('over')
    expect(state.ending).toBe('full')
  })
})

describe('steer', () => {
  it('starts a game that waits, and resumes a paused one', () => {
    expect(steer(startGame(0), 'up').status).toBe('playing')
    expect(steer(playing({ status: 'paused' }), 'up').status).toBe('playing')
    const over = playing({ status: 'over' })
    expect(steer(over, 'up')).toBe(over)
  })

  it('lines up quick turns and makes one per move', () => {
    let state = playing({ food: { col: 0, row: 0 } })
    state = steer(steer(state, 'up'), 'left')
    expect(state.turns).toEqual(['up', 'left'])
    state = moves(state, 2)
    expect(state.snake[0]).toEqual({ col: 4, row: 6 })
    expect(state.direction).toBe('left')
    expect(state.turns).toEqual([])
  })

  it('ignores a U-turn, also against a turn that still waits', () => {
    const state = playing()
    expect(steer(state, 'left')).toBe(state)
    expect(steer(steer(state, 'up'), 'down').turns).toEqual(['up'])
  })

  it('remembers only a few turns', () => {
    let state = playing()
    for (const direction of ['up', 'left', 'down', 'right', 'up'] as const) {
      state = steer(state, direction)
    }
    expect(state.turns).toEqual(['up', 'left', 'down'])
  })
})

describe('gameReducer', () => {
  it('pauses and goes on', () => {
    const paused = gameReducer(playing(), { type: 'togglePause' })
    expect(paused.status).toBe('paused')
    expect(gameReducer(paused, { type: 'togglePause' }).status).toBe('playing')
    expect(gameReducer(paused, { type: 'pause' })).toBe(paused)
    const ready = startGame(0)
    expect(gameReducer(ready, { type: 'togglePause' }).status).toBe('playing')
  })

  it('starts a new game and keeps the best score', () => {
    const over = playing({ status: 'over', score: 4, best: 9, round: 2 })
    const next = gameReducer(over, { type: 'new', random: 0 })
    expect(next.status).toBe('ready')
    expect(next.score).toBe(0)
    expect(next.best).toBe(9)
    expect(next.round).toBe(3)
  })
})
