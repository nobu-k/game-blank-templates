import { afterEach, describe, expect, it, vi } from 'vitest'
import { loadBestMoves, saveBestMoves } from './bestMoves.ts'
import { bestColor, isOneColor, region } from './game.ts'
import {
  createBoard,
  gameReducer,
  isLost,
  isOver,
  startGame,
} from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import { COLORS, MOVE_LIMITS, SIZES } from './types.ts'
import type { GameState } from './types.ts'

/** Random numbers that come out the same in every run. */
function seeded(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1664525 + 1013904223) % 4294967296
    return state / 4294967296
  }
}

const pick = (state: GameState, color: number) =>
  gameReducer(state, { type: 'pick', color })

const small = boardFrom(`
  0 1 2
  1 1 2
  2 2 2
`)

describe('createBoard', () => {
  it.each(SIZES)('makes %i × %i boards with every color', (size) => {
    const board = createBoard(size, seeded(size))
    expect(board).toHaveLength(size)
    expect(board.every((squares) => squares.length === size)).toBe(true)
    expect(new Set(board.flat())).toEqual(
      new Set(Array.from({ length: COLORS }, (_, color) => color)),
    )
  })
})

describe('gameReducer', () => {
  const start = startGame(14, small, {})

  it('floods the region with the color picked', () => {
    const next = pick(start, 1)
    expect(draw(next.board)).toBe('1 1 2\n1 1 2\n2 2 2')
    expect(next.moves).toBe(1)
    expect(next.last).toEqual({ color: 1, gained: 3 })
  })

  it('picks the color of a square that was clicked', () => {
    const next = gameReducer(start, {
      type: 'pickAt',
      cell: { col: 2, row: 2 },
    })
    expect(draw(next.board)).toBe('2 1 2\n1 1 2\n2 2 2')
    expect(next.last).toEqual({ color: 2, gained: 0 })
  })

  it('ignores picks that would change nothing', () => {
    expect(pick(start, 0)).toBe(start)
    expect(pick(start, 6)).toBe(start)
    expect(pick(start, -1)).toBe(start)
    expect(
      gameReducer(start, { type: 'pickAt', cell: { col: 3, row: 0 } }),
    ).toBe(start)
  })

  it('wins when the board is one color, and keeps the fewest moves', () => {
    const won = pick(pick(start, 1), 2)
    expect(isOneColor(won.board)).toBe(true)
    expect(won.isRecord).toBe(true)
    expect(won.best).toEqual({ 14: 2 })
    expect(pick(won, 0)).toBe(won)
    expect(gameReducer(won, { type: 'hint' })).toBe(won)

    const slower = pick(pick(pick(startGame(14, small, won.best), 2), 1), 2)
    expect(isOneColor(slower.board)).toBe(true)
    expect(slower.isRecord).toBe(false)
    expect(slower.best).toEqual({ 14: 2 })
  })

  it('ends the game when the moves run out', () => {
    const board = createBoard(10, seeded(5))
    let state = startGame(10, board, {})
    for (let move = 0; move < MOVE_LIMITS[10]; move++) {
      expect(isOver(state)).toBe(false)
      state = pick(state, move % 2 === 0 ? 4 : 5)
    }
    if (!isOneColor(state.board)) {
      expect(isLost(state)).toBe(true)
      expect(pick(state, 0)).toBe(state)
    }
  })

  it('marks the best color as a hint until the next move', () => {
    const hinted = gameReducer(start, { type: 'hint' })
    expect(hinted.hint).toBe(1)
    expect(pick(hinted, 2).hint).toBeNull()
  })

  it('restarts the same board and keeps the best', () => {
    const played = pick(startGame(14, small, { 10: 7 }), 2)
    const restarted = gameReducer(played, { type: 'restart' })
    expect(restarted.board).toBe(small)
    expect(restarted.moves).toBe(0)
    expect(restarted.best).toEqual({ 10: 7 })
  })

  it('starts a new game of another size without losing the best', () => {
    const won = pick(pick(start, 1), 2)
    const board = createBoard(18, seeded(3))
    const next = gameReducer(won, { type: 'new', size: 18, board })
    expect(next).toMatchObject({ size: 18, board, moves: 0, hint: null })
    expect(next.best).toEqual({ 14: 2 })
  })

  it.each(SIZES)('follows hints to fill %i × %i boards', (size) => {
    const random = seeded(size * 11)
    let wins = 0
    for (let game = 0; game < 10; game++) {
      let board = createBoard(size, random)
      let moves = 0
      while (!isOneColor(board)) {
        const color = bestColor(board)
        const grown = gameReducer(startGame(size, board, {}), {
          type: 'pick',
          color,
        })
        expect(region(grown.board).length).toBeGreaterThan(region(board).length)
        board = grown.board
        moves++
      }
      if (moves <= MOVE_LIMITS[size]) wins++
    }
    // The hint is greedy: often good enough, not always.
    expect(wins).toBeGreaterThan(0)
  })
})

describe('best moves', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('loads only whole numbers above 0', () => {
    const stored = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
    })
    stored.set(
      'classic-games.flood.best',
      JSON.stringify({ 10: 15, 14: 'twenty', 18: 2.5, 12: 4 }),
    )
    expect(loadBestMoves()).toEqual({ 10: 15 })

    saveBestMoves({ 18: 30 })
    expect(loadBestMoves()).toEqual({ 18: 30 })
  })

  it('starts with no best when storage is blocked', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('blocked')
      },
    })
    expect(loadBestMoves()).toEqual({})
  })
})
