import { describe, expect, it } from 'vitest'
import { mazeFrom } from './drawings.ts'
import { advance, gameReducer, move, startRound } from './gameState.ts'
import { HOLD_SECONDS, REPEAT_SECONDS, SQUARES, START } from './types.ts'
import type { BestTimes, GameState } from './types.ts'

const NO_BEST: BestTimes = { small: null, medium: null, large: null }

/** A corridor along the top, then down the right side to the exit. */
const CORNER = mazeFrom(`
  +---+---+---+---+---+---+---+---+
  |                               |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                           |   |
  +---+---+---+---+---+---+---+   +
  |                               |
  +---+---+---+---+---+---+---+---+
`)

/** A small round, ready to walk, in the maze above. */
function ready(changes: Partial<GameState> = {}): GameState {
  return { ...startRound('small', 1, NO_BEST, false), maze: CORNER, ...changes }
}

function walk(state: GameState, directions: string): GameState {
  for (const letter of directions) {
    const direction = ({ u: 'up', r: 'right', d: 'down', l: 'left' } as const)[
      letter as 'u' | 'r' | 'd' | 'l'
    ]
    state = move(state, direction)
  }
  return state
}

const TO_EXIT = 'rrrrrrrddddddd'

describe('startRound', () => {
  it('starts at the top left, ready for the first step', () => {
    const state = startRound('medium', 7, NO_BEST, false)
    expect(state.status).toBe('ready')
    expect(state.player).toEqual(START)
    expect(state.maze).toHaveLength(SQUARES.medium)
    expect(state.trail[0][0]).toBe(true)
    expect(state.trail.flat().filter(Boolean)).toHaveLength(1)
  })

  it('makes the same maze for the same seed, and others for others', () => {
    const maze = (seed: number) =>
      startRound('small', seed, NO_BEST, false).maze
    expect(maze(3)).toEqual(maze(3))
    expect(maze(3)).not.toEqual(maze(4))
  })

  it('gives a carving all the random numbers it needs, on every size', () => {
    for (const size of ['small', 'medium', 'large'] as const) {
      expect(() => startRound(size, 1, NO_BEST, false)).not.toThrow()
    }
  })

  it('shows the carving first when asked to', () => {
    const state = startRound('small', 7, NO_BEST, true)
    expect(state.status).toBe('carving')
    expect(state.carving?.walk[0]).toEqual(START)
    const walls = state.carving?.maze.flat() ?? []
    expect(walls.every((each) => each.up && each.left)).toBe(true)
  })
})

describe('move', () => {
  it('steps where no wall is in the way, and leaves a trail', () => {
    const state = walk(ready(), 'rr')
    expect(state.player).toEqual({ col: 2, row: 0 })
    expect(state.steps).toBe(2)
    expect(state.status).toBe('playing')
    expect(state.trail[0].slice(0, 4)).toEqual([true, true, true, false])
  })

  it('stops at walls and at the edge, and says which', () => {
    const wall = move(ready(), 'down')
    expect(wall.player).toEqual(START)
    expect(wall.steps).toBe(0)
    expect(wall.status).toBe('ready')
    expect(wall.bump).toEqual({ kind: 'wall', direction: 'down', count: 1 })
    const edge = move(wall, 'up')
    expect(edge.bump).toEqual({ kind: 'edge', direction: 'up', count: 2 })
    expect(move(edge, 'right').bump).toBeNull()
  })

  it('wins at the exit, and keeps the time as a best', () => {
    const state = walk(ready({ seconds: 12.345 }), TO_EXIT)
    expect(state.status).toBe('won')
    expect(state.steps).toBe(14)
    expect(state.seconds).toBe(12.3)
    expect(state.isRecord).toBe(true)
    expect(state.best.small).toBe(12.3)
    expect(move(state, 'up')).toBe(state)
  })

  it('keeps only a faster time, and none with Show way', () => {
    const best = { ...NO_BEST, small: 10 }
    const slower = walk(ready({ best, seconds: 11 }), TO_EXIT)
    expect([slower.isRecord, slower.best.small]).toEqual([false, 10])
    const faster = walk(ready({ best, seconds: 9 }), TO_EXIT)
    expect([faster.isRecord, faster.best.small]).toEqual([true, 9])
    const helped = walk(ready({ best, seconds: 9, helped: true }), TO_EXIT)
    expect([helped.isRecord, helped.best.small]).toEqual([false, 10])
  })
})

describe('advance', () => {
  it('runs the clock only while playing, and never backwards', () => {
    expect(advance(ready(), 1).seconds).toBe(0)
    const playing = move(ready(), 'right')
    expect(advance(playing, 0.5).seconds).toBe(0.5)
    expect(advance(playing, -0.01).seconds).toBe(0)
    const won = walk(ready(), TO_EXIT)
    expect(advance(won, 1)).toBe(won)
  })

  it('walks on while a key is held, after a pause', () => {
    let state = gameReducer(ready(), { type: 'press', direction: 'right' })
    expect(state.player).toEqual({ col: 1, row: 0 })
    state = advance(state, HOLD_SECONDS - 0.01)
    expect(state.player).toEqual({ col: 1, row: 0 })
    state = advance(state, 0.02)
    expect(state.player).toEqual({ col: 2, row: 0 })
    state = advance(state, REPEAT_SECONDS)
    expect(state.player).toEqual({ col: 3, row: 0 })
    state = gameReducer(state, { type: 'release', direction: 'right' })
    expect(advance(state, 1).player).toEqual({ col: 3, row: 0 })
  })

  it('walks the way of the key pressed last', () => {
    let state = ready({ player: { col: 7, row: 0 } })
    state = gameReducer(state, { type: 'press', direction: 'left' })
    state = gameReducer(state, { type: 'press', direction: 'down' })
    expect(state.player).toEqual({ col: 6, row: 0 })
    state = gameReducer(state, { type: 'press', direction: 'right' })
    state = gameReducer(state, { type: 'release', direction: 'left' })
    expect(state.held).toEqual(['down', 'right'])
    state = gameReducer(state, { type: 'releaseAll' })
    expect(state.held).toEqual([])
  })

  it('carves the maze bit by bit, and then waits for the first step', () => {
    // A first frame a little before the last one changes nothing.
    let state = advance(startRound('small', 5, NO_BEST, true), -0.004)
    expect(state.carving?.stack).toEqual([START])
    state = advance(state, 0.3)
    expect(state.status).toBe('carving')
    const carved = state.carving!.carved.flat().filter(Boolean).length
    expect(carved).toBeGreaterThan(1)
    expect(carved).toBeLessThan(64)
    // The walls are down only between carved squares.
    expect(state.carving!.stack.length).toBeGreaterThan(1)
    for (let i = 0; i < 100 && state.status === 'carving'; i++) {
      state = advance(state, 0.05)
    }
    expect(state.status).toBe('ready')
    expect(state.carving).toBeNull()
    expect(state.seconds).toBe(0)
  })
})

describe('gameReducer', () => {
  it('skips the carving with a key, a tap or a swipe, without a step', () => {
    const carving = startRound('small', 5, NO_BEST, true)
    for (const action of [
      { type: 'skip' },
      { type: 'press', direction: 'right' },
      { type: 'step', direction: 'right' },
      { type: 'walkTo', cell: { col: 1, row: 0 } },
    ] as const) {
      const state = gameReducer(carving, action)
      expect(state.status).toBe('ready')
      expect(state.player).toEqual(START)
      expect(state.held).toEqual([])
    }
  })

  it('steps to a square next to you that is clicked', () => {
    const state = gameReducer(ready(), {
      type: 'walkTo',
      cell: { col: 1, row: 0 },
    })
    expect(state.player).toEqual({ col: 1, row: 0 })
    const far = gameReducer(state, { type: 'walkTo', cell: { col: 3, row: 0 } })
    expect(far.player).toEqual({ col: 1, row: 0 })
    expect(far.bump?.kind).toBe('far')
    const same = gameReducer(state, { type: 'walkTo', cell: state.player })
    expect(same).toBe(state)
  })

  it('shows the way, and remembers that it did', () => {
    const shown = gameReducer(ready(), { type: 'toggleWay' })
    expect([shown.showWay, shown.helped]).toEqual([true, true])
    const hidden = gameReducer(shown, { type: 'toggleWay' })
    expect([hidden.showWay, hidden.helped]).toEqual([false, true])
  })

  it('starts a new round and keeps the best times', () => {
    const won = walk(ready({ seconds: 8 }), TO_EXIT)
    const next = gameReducer(won, {
      type: 'new',
      size: 'large',
      seed: 9,
      animate: false,
    })
    expect(next.size).toBe('large')
    expect(next.maze).toHaveLength(SQUARES.large)
    expect(next.status).toBe('ready')
    expect([next.steps, next.seconds, next.helped]).toEqual([0, 0, false])
    expect(next.best.small).toBe(8)
    expect(next.round).toBe(won.round + 1)
  })
})
