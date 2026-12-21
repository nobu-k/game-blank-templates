import { afterEach, describe, expect, it, vi } from 'vitest'
import { loadBestPresses, saveBestPresses } from './bestPresses.ts'
import { countLit, isSolved } from './game.ts'
import {
  createPuzzle,
  gameReducer,
  hintFor,
  pressAll,
  startGame,
} from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import { SIZES } from './types.ts'
import type { Cell, GameState } from './types.ts'

/** Random numbers that come out the same in every run. */
function seeded(seed: number): () => number {
  let state = seed
  return () => {
    state = (state * 1664525 + 1013904223) % 4294967296
    return state / 4294967296
  }
}

const plus = boardFrom(`
  . # .
  # # #
  . # .
`)
const middle = { col: 1, row: 1 }
const pressAt = (state: GameState, cell: Cell) =>
  gameReducer(state, { type: 'press', cell })

describe('createPuzzle', () => {
  it.each(SIZES)('makes %i × %i puzzles with lights on', (size) => {
    const random = seeded(size)
    for (let game = 0; game < 50; game++) {
      const board = createPuzzle(size, random)
      expect(board).toHaveLength(size)
      expect(board.every((row) => row.length === size)).toBe(true)
      expect(countLit(board)).toBeGreaterThan(0)
    }
  })

  it('tries again when the random presses cancel out', () => {
    // Twelve zeros press the top left light six times: a dark board.
    const rest = seeded(1)
    let calls = 0
    const random = () => (calls++ < 12 ? 0 : rest())
    expect(countLit(createPuzzle(3, random))).toBeGreaterThan(0)
  })
})

describe('hintFor', () => {
  it.each(SIZES)('solves any %i × %i puzzle in at most three hints', (size) => {
    const random = seeded(size * 7)
    for (let game = 0; game < 200; game++) {
      let board = createPuzzle(size, random)
      for (let hints = 0; !isSolved(board); hints++) {
        expect(hints).toBeLessThan(3)
        const { cells } = hintFor(board)
        expect(cells.length).toBeGreaterThan(0)
        board = pressAll(board, cells)
      }
    }
  })

  it('marks lights in the top row once only the bottom row is lit', () => {
    const board = boardFrom(`
      . . . . .
      . . . . .
      . . . . .
      . . . . .
      # . . . #
    `)
    const hint = hintFor(board)
    expect(hint.isTopRow).toBe(true)
    expect(draw(board, hint.cells)).toBe(
      'x x . . .\n. . . . .\n. . . . .\n. . . . .\n# . . . #',
    )
  })

  it('marks nothing on a dark board', () => {
    expect(hintFor(pressAll(plus, [middle])).cells).toEqual([])
  })
})

describe('gameReducer', () => {
  const start = startGame(3, plus, {})

  it('counts presses and records the fewest when every light is off', () => {
    const solved = pressAt(start, middle)
    expect(isSolved(solved.board)).toBe(true)
    expect(solved.presses).toBe(1)
    expect(solved.isRecord).toBe(true)
    expect(solved.best).toEqual({ 3: 1 })
  })

  it('keeps a best that took fewer presses', () => {
    let state = startGame(3, plus, { 3: 1, 5: 9 })
    state = pressAt(state, { col: 0, row: 0 })
    state = pressAt(state, { col: 0, row: 0 })
    state = pressAt(state, middle)
    expect(state.presses).toBe(3)
    expect(isSolved(state.board)).toBe(true)
    expect(state.isRecord).toBe(false)
    expect(state.best).toEqual({ 3: 1, 5: 9 })
  })

  it('ignores presses off the board and after the win', () => {
    expect(pressAt(start, { col: 3, row: 0 })).toBe(start)
    const solved = pressAt(start, middle)
    expect(pressAt(solved, middle)).toBe(solved)
  })

  it('keeps the rest of a hint while its marked lights are pressed', () => {
    const board = boardFrom('# . .\n. . .\n. . .')
    const hinted = gameReducer(startGame(3, board, {}), { type: 'hint' })
    expect(hinted.hint?.cells).toHaveLength(3)

    const marked = pressAt(hinted, { col: 1, row: 2 })
    expect(marked.hint?.cells).toHaveLength(2)
    expect(pressAt(marked, { col: 2, row: 0 }).hint).toBeNull()

    const done = pressAt(pressAt(marked, { col: 0, row: 1 }), { col: 0, row: 2 })
    expect(done.hint).toBeNull()
    expect(draw(done.board)).toBe('. . .\n. . .\n# . #')
  })

  it('restarts the same puzzle and keeps the best', () => {
    const played = pressAt(startGame(3, plus, { 4: 7 }), { col: 2, row: 2 })
    expect(played.presses).toBe(1)
    const restarted = gameReducer(played, { type: 'restart' })
    expect(restarted.board).toBe(plus)
    expect(restarted.presses).toBe(0)
    expect(restarted.best).toEqual({ 4: 7 })
  })

  it('starts a new game of another size without losing the best', () => {
    const solved = pressAt(start, middle)
    const board = createPuzzle(5, seeded(3))
    const next = gameReducer(solved, { type: 'new', size: 5, board })
    expect(next).toMatchObject({ size: 5, board, presses: 0, hint: null })
    expect(next.best).toEqual({ 3: 1 })
  })
})

describe('best presses', () => {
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
      'classic-games.lightsout.best',
      JSON.stringify({ 3: 4, 4: 'seven', 5: 2.5 }),
    )
    expect(loadBestPresses()).toEqual({ 3: 4 })

    saveBestPresses({ 5: 9 })
    expect(loadBestPresses()).toEqual({ 5: 9 })
  })

  it('starts with no best when storage is blocked', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('blocked')
      },
    })
    expect(loadBestPresses()).toEqual({})
  })
})
