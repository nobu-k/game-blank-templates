import { describe, expect, it } from 'vitest'
import { gridFrom } from './grids.ts'
import {
  formatTime,
  gameReducer,
  pickPuzzle,
  secondsTaken,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { PUZZLES } from './puzzles.ts'
import type { GameState, Position } from './types.ts'

const noBest = { easy: null, medium: null, hard: null }

// Cell 0 is empty and 2, 3, 6 or 8 fit there, cell 1 is a given 4, and only
// a 6 fits in cell 2.
const givens = gridFrom(`
  . 4 . | 7 . 9 | 1 5 .
  . . . | . 8 . | 7 4 .
  . . . | 5 . 4 | 2 . .
  . . . | . 7 2 | 4 . .
  5 8 1 | . 4 . | 9 2 7
  . . 4 | 9 5 . | . . .
  . . 2 | 6 . 3 | . . .
  . 7 8 | . 9 . | . . .
  . 9 3 | 8 . 7 | . 6 .
`)
const solution = gridFrom(`
  2 4 6 | 7 3 9 | 1 5 8
  9 3 5 | 2 8 1 | 7 4 6
  8 1 7 | 5 6 4 | 2 9 3
  3 6 9 | 1 7 2 | 4 8 5
  5 8 1 | 3 4 6 | 9 2 7
  7 2 4 | 9 5 8 | 6 3 1
  4 5 2 | 6 1 3 | 8 7 9
  6 7 8 | 4 9 5 | 3 1 2
  1 9 3 | 8 2 7 | 5 6 4
`)
const start: GameState = {
  ...startGame('easy', 0, noBest, 0),
  givens,
  grid: givens,
  solution,
}
const empties = start.grid.flatMap((digit, cell) => (digit === 0 ? [cell] : []))

const at = (cell: number): Position => ({ row: Math.floor(cell / 9), col: cell % 9 })
const select = (cell: number): GameAction => ({ type: 'select', position: at(cell) })
const enter = (digit: number, now = 1000): GameAction => ({ type: 'enter', digit, now })
const pencil: GameAction = { type: 'pencil' }
const hint = (now = 1000): GameAction => ({ type: 'hint', now })
const play = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

/** Writes the solution into every empty cell, the last one at `now`. */
function solveAll(state: GameState, now: number): GameState {
  return empties.reduce(
    (each, cell) => play(each, select(cell), enter(solution[cell], now)),
    state,
  )
}

describe('startGame', () => {
  it('starts the puzzle with no marks and nothing selected', () => {
    const fresh = startGame('medium', 1, noBest, 0)
    expect(fresh.givens).toEqual(gridFrom(PUZZLES.medium[1][0]))
    expect(fresh.solution).toEqual(gridFrom(PUZZLES.medium[1][1]))
    expect(fresh.grid).toEqual(fresh.givens)
    expect(fresh.marks).toHaveLength(81)
    expect(fresh.marks.every((marks) => marks.length === 0)).toBe(true)
    expect(fresh.selected).toBeNull()
  })
})

describe('gameReducer', () => {
  it('writes and erases digits, but leaves the givens alone', () => {
    const written = play(start, select(0), enter(2))
    expect(written.grid[0]).toBe(2)
    expect(play(written, enter(0)).grid[0]).toBe(0)

    const given = play(start, select(1), enter(5))
    expect(given.grid[1]).toBe(4)
    expect(given.notice).toEqual({ type: 'given' })
  })

  it('does nothing with a digit while no cell is selected', () => {
    expect(play(start, enter(5))).toBe(start)
  })

  it('moves the selection with the arrows, staying on the grid', () => {
    const first = play(start, { type: 'move', rows: 1, cols: 0 })
    expect(first.selected).toEqual({ row: 0, col: 0 })
    const moved = play(first, { type: 'move', rows: 1, cols: 0 }, { type: 'move', rows: 0, cols: -1 })
    expect(moved.selected).toEqual({ row: 1, col: 0 })
    const corner = play(start, select(80), { type: 'move', rows: 1, cols: 1 })
    expect(corner.selected).toEqual({ row: 8, col: 8 })
  })

  it('pencils marks in and out, but only in empty cells', () => {
    const marked = play(start, pencil, select(0), enter(2), enter(3), enter(8), enter(2))
    expect(marked.marks[0]).toEqual([3, 8])
    expect(marked.grid[0]).toBe(0)
    expect(play(marked, enter(0)).marks[0]).toEqual([])

    const filled = play(start, select(0), enter(2), pencil, enter(3))
    expect(filled.marks[0]).toEqual([])
    expect(filled.notice).toEqual({ type: 'filled' })
  })

  it('rubs out the same pencil mark around a new digit', () => {
    // Cells 0 and 2 share row 0 with cell 4; cell 80 is far away.
    const marked = play(start, pencil, select(0), enter(3), select(2), enter(3), select(80), enter(3), pencil)
    const next = play(marked, select(4), enter(3))
    expect(next.marks[0]).toEqual([])
    expect(next.marks[2]).toEqual([])
    expect(next.marks[80]).toEqual([3])
  })

  it('fills in the candidates of every empty cell as marks', () => {
    const filled = play(start, { type: 'fillMarks' })
    expect(filled.marks[0]).toEqual([2, 3, 6, 8])
    expect(filled.marks[2]).toEqual([6])
    expect(filled.marks[1]).toEqual([])
  })

  it('gives a hint where only one digit fits', () => {
    const next = play(start, hint())
    expect(next.grid[2]).toBe(6)
    expect(next.hints).toBe(1)
    expect(next.selected).toEqual(at(2))
    expect(next.notice).toEqual({ type: 'hint', cell: 2, digit: 6 })
  })

  it('points out a wrong digit before it gives a hint', () => {
    const next = play(start, select(80), enter(1), hint())
    expect(next.notice).toEqual({ type: 'wrong', cell: 80 })
    expect(next.selected).toEqual(at(80))
    expect(next.grid).toEqual(play(start, select(80), enter(1)).grid)
  })

  it('says so when no cell has only one digit left', () => {
    // Two pairs of cells could each take a 4 and a 6 either way round.
    const stuck = solution.map((digit, cell) => ([22, 23, 40, 41].includes(cell) ? 0 : digit))
    const next = play({ ...start, grid: stuck }, hint())
    expect(next.grid).toBe(stuck)
    expect(next.notice).toEqual({ type: 'stuck' })
  })

  it('ends a solved game and records the time without hints as the best', () => {
    const done = solveAll(start, 65_000)
    expect(done.endedAt).toBe(65_000)
    expect(done.isRecord).toBe(true)
    expect(done.best.easy).toBe(65)
    expect(play(done, select(0), enter(0)).grid).toBe(done.grid)
    expect(play(done, hint()).grid).toBe(done.grid)
  })

  it('keeps a faster best time', () => {
    const done = solveAll({ ...start, best: { ...noBest, easy: 50 } }, 65_000)
    expect(done.isRecord).toBe(false)
    expect(done.best.easy).toBe(50)
  })

  it('doesn’t count a game with hints for the best time', () => {
    const done = solveAll(play(start, hint()), 65_000)
    expect(done.endedAt).toBe(65_000)
    expect(done.isRecord).toBe(false)
    expect(done.best).toBe(noBest)
  })

  it('shows the solution when the player gives up', () => {
    const next = play(start, select(0), enter(3), { type: 'giveUp', now: 5000 })
    expect(next.shown).toEqual(solution)
    expect(next.grid[0]).toBe(3)
    expect(next.endedAt).toBe(5000)
    expect(next.best).toBe(noBest)
    expect(play(next, select(2), enter(6)).grid).toBe(next.grid)
  })

  it('starts a new game and keeps the best times', () => {
    const best = { ...noBest, hard: 300 }
    const next = play({ ...start, best }, { type: 'new', level: 'hard', number: 2, now: 9000 })
    expect(next.level).toBe('hard')
    expect(next.givens).toEqual(gridFrom(PUZZLES.hard[2][0]))
    expect(next.startedAt).toBe(9000)
    expect(next.best).toBe(best)
  })
})

describe('pickPuzzle', () => {
  it('picks any puzzle of the level but the last one', () => {
    for (const value of [0, 0.3, 0.6, 0.999]) {
      const number = pickPuzzle('medium', 3, () => value)
      expect(number).not.toBe(3)
      expect(PUZZLES.medium[number]).toBeDefined()
    }
  })
})

describe('time', () => {
  it('counts whole seconds until the end of the game', () => {
    expect(secondsTaken(start, 4_999)).toBe(4)
    expect(secondsTaken({ ...start, endedAt: 61_000 }, 99_000)).toBe(61)
  })

  it('shows minutes and seconds', () => {
    expect(formatTime(0)).toBe('0:00')
    expect(formatTime(65)).toBe('1:05')
    expect(formatTime(600)).toBe('10:00')
  })
})
