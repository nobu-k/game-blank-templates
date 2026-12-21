import { describe, expect, it } from 'vitest'
import { cellsOf } from './game.ts'
import {
  advance,
  emptyWell,
  fallSeconds,
  gameReducer,
  levelFor,
  spawn,
  startGame,
} from './gameState.ts'
import { drawWell, wellFrom } from './testWells.ts'
import { CLEAR_SECONDS, LOCK_SECONDS, SHAPES } from './types.ts'
import type { GameAction } from './gameState.ts'
import type { GameState, Piece, Shape } from './types.ts'

function playing(changes: Partial<GameState> = {}): GameState {
  return { ...startGame(0, () => 0), status: 'playing', ...changes }
}

const act = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

/** Advances in steps of a tenth of a second, `seconds` long. */
function wait(state: GameState, seconds: number): GameState {
  for (let time = 0; time < seconds - 1e-9; time += 0.1) {
    state = advance(state, 0.1, () => 0)
  }
  return state
}

const piece = (shape: Shape, col: number, row: number): Piece => ({
  ...spawn(shape),
  col,
  row,
})

/** The columns of the falling piece. */
const colsOf = (state: GameState) =>
  cellsOf(state.piece!).map((cell) => cell.col)

/** An I piece standing up in the third column of its box. */
const uprightI = (col: number, row: number): Piece => ({
  ...piece('I', col, row),
  blocks: [0, 1, 2, 3].map((each) => ({ col: 2, row: each })),
})

/** Bottom rows with a gap at column 0, where an upright I piece fits. */
const gapAtLeft = wellFrom(`
  . Z Z Z Z Z Z Z Z Z
  . Z Z Z Z Z Z Z Z Z
  . Z Z Z Z Z Z Z Z Z
  . Z Z Z Z Z Z Z Z Z
`)

describe('startGame', () => {
  it('waits for the first key, with a piece at the top and the next known', () => {
    const state = startGame(7, () => 0)
    expect(state.status).toBe('ready')
    expect(state.best).toBe(7)
    expect(state.well).toEqual(emptyWell())
    expect(state.piece).toEqual(spawn('I'))
    expect(state.next).toBe('O')
    expect(state.bag).toEqual(['T', 'S', 'Z', 'J', 'L'])
  })

  it('puts every shape in the middle of the top row', () => {
    for (const shape of SHAPES) {
      const cols = cellsOf(spawn(shape)).map((cell) => cell.col)
      const rows = cellsOf(spawn(shape)).map((cell) => cell.row)
      expect(Math.min(...cols) + Math.max(...cols)).toBeGreaterThanOrEqual(8)
      expect(Math.min(...cols) + Math.max(...cols)).toBeLessThanOrEqual(10)
      expect(Math.min(...rows)).toBeLessThanOrEqual(1)
    }
  })
})

describe('advance', () => {
  it('does nothing unless the game is being played', () => {
    for (const status of ['ready', 'paused', 'over'] as const) {
      const state = playing({ status })
      expect(advance(state, 1)).toBe(state)
    }
  })

  it('lets the piece fall one row a second at level 1', () => {
    const start = playing()
    const waiting = advance(start, 0.6)
    expect(waiting.piece).toBe(start.piece)
    const fallen = advance(waiting, 0.5)
    expect(fallen.piece?.row).toBe(1)
    expect(fallen.wait).toBeCloseTo(0.1)
  })

  it('falls at most one row at a time, however long the wait', () => {
    expect(advance(playing(), 10).piece?.row).toBe(1)
  })

  it('falls faster at higher levels', () => {
    expect(levelFor(0)).toBe(1)
    expect(levelFor(9)).toBe(1)
    expect(levelFor(10)).toBe(2)
    expect(fallSeconds(playing({ lines: 20 }))).toBeCloseTo(0.5)
  })

  it('locks a piece that lies on something, a moment later', () => {
    const start = playing({ piece: piece('O', 4, 18) })
    const lying = wait(start, 0.9)
    expect(lying.piece).toEqual(start.piece)
    const locked = wait(lying, 0.2)
    expect(drawWell(locked.well)).toBe(
      drawWell(wellFrom(`
        . . . . O O . . . .
        . . . . O O . . . .
      `)),
    )
    // The next piece comes in, and another shape is lined up.
    expect(locked.piece).toEqual(spawn(start.next))
    expect(locked.next).toBe(start.bag[0])
    expect(locked.bag).toEqual(start.bag.slice(1))
  })

  it('waits LOCK_SECONDS before locking, even when pieces fall fast', () => {
    const start = playing({ piece: piece('O', 4, 18), lines: 150 })
    expect(wait(start, LOCK_SECONDS - 0.1).piece).toBe(start.piece)
    expect(wait(start, LOCK_SECONDS + 0.1).piece).not.toBe(start.piece)
  })

  it('flashes full rows, then clears them and brings the next piece', () => {
    const start = playing({ well: gapAtLeft, piece: piece('I', -2, 15) })
    const upright = act(start, { type: 'rotate' })
    expect(colsOf(upright)).toEqual([0, 0, 0, 0])
    const dropped = act(upright, { type: 'hardDrop', random: 0 })
    expect(dropped.piece).toBeUndefined()
    expect(dropped.clearing).toEqual([16, 17, 18, 19])
    expect(dropped.lines).toBe(4)
    expect(dropped.score).toBe(1600)
    expect(dropped.lastClear).toEqual({
      lines: 4,
      points: 1600,
      level: undefined,
    })

    const flashing = advance(dropped, CLEAR_SECONDS - 0.05)
    expect(flashing.piece).toBeUndefined()
    const cleared = advance(flashing, 0.1, () => 0)
    expect(cleared.well).toEqual(emptyWell())
    expect(cleared.clearing).toEqual([])
    expect(cleared.piece).toEqual(spawn(start.next))
  })

  it('scores more at higher levels, and says when the level goes up', () => {
    const start = playing({
      well: wellFrom('. Z Z Z Z Z Z Z Z Z'),
      piece: piece('I', -2, 0),
      lines: 19,
    })
    const dropped = act(
      start,
      { type: 'rotate' },
      { type: 'hardDrop', random: 0 },
    )
    expect(dropped.score).toBe(200)
    expect(dropped.lines).toBe(20)
    expect(dropped.lastClear).toEqual({ lines: 1, points: 200, level: 3 })
  })

  it('only counts full rows that the piece landed in', () => {
    // A full row that is already there, from code still being written in learn/
    const start = playing({
      well: wellFrom('Z Z Z Z Z Z Z Z Z Z'),
      piece: piece('O', 0, 0),
    })
    const dropped = act(start, { type: 'hardDrop', random: 0 })
    expect(dropped.clearing).toEqual([])
    expect(dropped.lines).toBe(0)
    expect(dropped.piece).toEqual(spawn(start.next))
  })

  it('ends when a new piece does not fit, and keeps the best score', () => {
    // A tower in the middle, right up to the second row
    const tower = wellFrom(
      Array.from({ length: 19 }, () => '. . . J J J J . . .').join('\n'),
    )
    const end = (score: number) =>
      act(playing({ well: tower, piece: piece('O', 0, 0), score, best: 50 }), {
        type: 'hardDrop',
        random: 0,
      })
    const over = end(10)
    expect(over.status).toBe('over')
    expect([over.best, over.isRecord]).toEqual([50, false])
    expect([end(90).best, end(90).isRecord]).toEqual([90, true])
  })
})

describe('gameReducer', () => {
  it('starts a game that waits, with the first move', () => {
    const moved = act(startGame(0, () => 0), { type: 'move', dx: -1 })
    expect(moved.status).toBe('playing')
    expect(moved.piece?.col).toBe(2)
  })

  it('moves the piece sideways, but not through a wall', () => {
    let state = playing()
    for (let i = 0; i < 10; i++) state = act(state, { type: 'move', dx: 1 })
    expect(Math.max(...cellsOf(state.piece!).map((cell) => cell.col))).toBe(9)
  })

  it('turns the piece, and pushes it off a wall to make room', () => {
    const upright = playing({ piece: uprightI(-2, 5) })
    expect(colsOf(upright)).toEqual([0, 0, 0, 0])
    const turned = act(upright, { type: 'rotate' })
    expect(colsOf(turned).sort()).toEqual([0, 1, 2, 3])
  })

  it('leaves the piece as it is when it can\'t turn', () => {
    // An upright I piece in a shaft one column wide
    const shaft = playing({
      well: wellFrom(
        Array.from({ length: 6 }, () => 'J J J J . J J J J J').join('\n'),
      ),
      piece: uprightI(2, 15),
    })
    expect(act(shaft, { type: 'rotate' })).toBe(shaft)
  })

  it('drops a row with a soft drop, or locks a piece that lies on something', () => {
    const start = playing({ wait: 0.7 })
    const down = act(start, { type: 'softDrop', random: 0 })
    expect(down.piece?.row).toBe(1)
    expect(down.wait).toBe(0)
    const lying = playing({ piece: piece('O', 0, 18) })
    const locked = act(lying, { type: 'softDrop', random: 0 })
    expect(locked.well[19][0]).toBe('O')
    expect(locked.piece).toEqual(spawn(lying.next))
  })

  it('drops all the way and locks with a hard drop', () => {
    const state = act(playing({ piece: piece('T', 0, 0) }), {
      type: 'hardDrop',
      random: 0,
    })
    expect(drawWell(state.well)).toBe(
      drawWell(wellFrom(`
        . T . . . . . . . .
        T T T . . . . . . .
      `)),
    )
  })

  it('pauses, ignores moves while paused, and goes on', () => {
    const paused = act(playing(), { type: 'togglePause' })
    expect(paused.status).toBe('paused')
    expect(act(paused, { type: 'move', dx: 1 })).toBe(paused)
    expect(act(paused, { type: 'pause' })).toBe(paused)
    expect(act(paused, { type: 'togglePause' }).status).toBe('playing')
    const over = playing({ status: 'over' })
    expect(act(over, { type: 'togglePause' })).toBe(over)
    expect(act(over, { type: 'hardDrop', random: 0 })).toBe(over)
  })

  it('starts a new game and keeps the best score', () => {
    const over = playing({ status: 'over', score: 400, best: 900, lines: 4 })
    const next = act(over, { type: 'new', random: [0.99, 0] })
    expect(next.status).toBe('ready')
    expect([next.score, next.lines, next.best]).toEqual([0, 0, 900])
    expect(next.piece?.shape).toBe('L')
    expect(next.next).toBe('I')
  })
})
