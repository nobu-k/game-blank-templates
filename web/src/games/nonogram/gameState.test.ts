import { describe, expect, it } from 'vitest'
import { isSolved } from './game.ts'
import {
  cluesFor,
  emptyGrid,
  formatTime,
  gameReducer,
  paint,
  secondsBetween,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { draw, gridFrom } from './grids.ts'
import { PICTURES } from './pictures.ts'
import type { BestTimes, Cell, GameState, Size, Tool } from './types.ts'

const at = (col: number, row: number): Cell => ({ col, row })

const press = (cell: Cell, tool: Tool = 'fill', now = 0): GameAction => ({
  type: 'press',
  cell,
  tool,
  now,
})
const drag = (cell: Cell): GameAction => ({ type: 'drag', cell })
const release = (now = 0): GameAction => ({ type: 'release', now })

/** Down and up on one square. */
const click = (cell: Cell, tool: Tool = 'fill', now = 0) => [
  press(cell, tool, now),
  release(now),
]

function play(state: GameState, ...actions: GameAction[]): GameState {
  return actions.reduce(gameReducer, state)
}

/** The row of a grid as text, such as `# . x`. */
const rowText = (state: GameState, row: number) =>
  draw(state.grid).split('\n')[row]

/** A game of the first picture of the size, with nothing filled in yet. */
function pictureGame(size: Size = 5, best: BestTimes = {}): GameState {
  const { name, color, grid } = PICTURES[size][0]
  const state = startGame(size, 'picture', 1, best)
  return { ...state, number: 0, name, color, clues: cluesFor(grid) }
}

/** Fills in every square of the picture, with one click each. */
function solve(state: GameState, now: number): GameState {
  const picture = PICTURES[state.size][state.number ?? 0].grid
  const clicks = picture.flatMap((line, row) =>
    line.flatMap((mark, col) =>
      mark === 'filled' ? click(at(col, row), 'fill', now) : [],
    ),
  )
  return play(state, ...clicks)
}

describe('cluesFor', () => {
  it('gives the runs of every row and every column', () => {
    const picture = gridFrom(`
      # # . #
      . . . .
      # . # #
      # # # #
    `)
    expect(cluesFor(picture)).toEqual({
      rows: [[2, 1], [], [1, 2], [4]],
      columns: [[1, 2], [1, 1], [2], [1, 2]],
    })
  })
})

describe('paint', () => {
  it('changes only the cells that hold the mark the stroke began on', () => {
    const cells = [at(0, 0), at(1, 0), at(2, 0), at(9, 9)]
    const next = paint(gridFrom('. x # .'), cells, 'empty', 'filled')
    expect(draw(next)).toBe('# x # .')
  })
})

describe('the clock', () => {
  it('counts whole seconds and stops at 99:59', () => {
    expect(secondsBetween(null, 5000)).toBe(0)
    expect(secondsBetween(1000, 2999)).toBe(1)
    expect(secondsBetween(0, 10 ** 9)).toBe(5999)
    expect(formatTime(65)).toBe('1:05')
    expect(formatTime(5999)).toBe('99:59')
  })
})

describe('startGame', () => {
  it('starts with an empty grid and the clues of a picture', () => {
    const state = startGame(10, 'picture', 3, {})
    const picture = PICTURES[10][state.number!]
    expect(state.grid).toEqual(emptyGrid(10))
    expect(state.name).toBe(picture.name)
    expect(state.clues).toEqual(cluesFor(picture.grid))
    expect(state.startedAt).toBeNull()
  })

  it('never picks the same picture twice in a row', () => {
    for (let seed = 0; seed < 30; seed++) {
      expect(startGame(5, 'picture', seed, {}, 2).number).not.toBe(2)
    }
  })

  it('makes a random puzzle without a name', () => {
    const state = startGame(5, 'random', 4, {})
    expect(state.number).toBeNull()
    expect(state.name).toBeNull()
    expect(state.clues.rows).toHaveLength(5)
    expect(state.clues.columns).toHaveLength(5)
  })
})

describe('gameReducer', () => {
  it('goes round filled, crossed out and empty, and starts the clock', () => {
    const filled = play(pictureGame(), ...click(at(1, 2), 'fill', 500))
    expect(filled.grid[2][1]).toBe('filled')
    expect(filled.startedAt).toBe(500)
    const crossed = play(filled, ...click(at(1, 2), 'fill', 900))
    expect(crossed.grid[2][1]).toBe('crossed')
    expect(crossed.startedAt).toBe(500)
    expect(play(crossed, ...click(at(1, 2))).grid[2][1]).toBe('empty')
  })

  it('crosses out with the cross tool, and takes a cross away again', () => {
    const crossed = play(pictureGame(), ...click(at(0, 0), 'cross'))
    expect(crossed.grid[0][0]).toBe('crossed')
    const cleared = play(crossed, ...click(at(0, 0), 'cross'))
    expect(cleared.grid[0][0]).toBe('empty')
  })

  it('paints a straight line while dragging, and takes back what it leaves', () => {
    const start = play(pictureGame(), ...click(at(2, 1), 'cross'))
    const dragged = play(start, press(at(0, 1)), drag(at(4, 2)))
    // The cross on the way stays: the stroke began on an empty square.
    expect(rowText(dragged, 1)).toBe('# # x # #')
    const back = play(dragged, drag(at(1, 1)))
    expect(rowText(back, 1)).toBe('# # x . .')
    const done = play(back, release())
    expect(done.stroke).toBeNull()
    expect(done.past).toHaveLength(2)
  })

  it('undoes one stroke at a time, and clears the grid', () => {
    const start = pictureGame()
    const one = play(start, ...click(at(0, 0)))
    const two = play(one, ...click(at(4, 4), 'cross'))
    expect(play(two, { type: 'undo' }).grid).toEqual(one.grid)
    const twice = play(two, { type: 'undo' }, { type: 'undo' })
    expect(twice.grid).toEqual(start.grid)
    expect(play(start, { type: 'undo' })).toBe(start)

    const cleared = play(two, { type: 'clear' })
    expect(cleared.grid).toEqual(emptyGrid(5))
    expect(play(cleared, { type: 'undo' }).grid).toEqual(two.grid)
    expect(play(cleared, { type: 'clear' })).toBe(cleared)
  })

  it('leaves a stroke that changed nothing out of Undo', () => {
    const start = pictureGame()
    const stroke = {
      from: at(0, 0),
      to: at(0, 0),
      was: 'empty' as const,
      mark: 'empty' as const,
      before: start.grid,
    }
    const done = play({ ...start, stroke }, release())
    expect(done.stroke).toBeNull()
    expect(done.past).toBe(start.past)
  })

  it('ends the game when the picture is solved, and records the best time', () => {
    const solved = solve(pictureGame(5, { 5: 100 }), 42_000)
    expect(solved.endedAt).toBe(42_000)
    expect(solved.isRecord).toBe(true)
    expect(solved.best).toEqual({ 5: 0 })
    expect(play(solved, ...click(at(0, 0)))).toBe(solved)
  })

  it('times from the first mark, and keeps a better best', () => {
    const start = pictureGame(10, { 10: 30 })
    const marked = play(start, ...click(at(0, 0), 'cross', 1000))
    const solved = solve(marked, 61_000)
    expect(solved.endedAt).toBe(61_000)
    expect(secondsBetween(solved.startedAt, solved.endedAt!)).toBe(60)
    expect(solved.isRecord).toBe(false)
    expect(solved.best).toEqual({ 10: 30 })
  })

  it('counts any grid that fits the clues as solved', () => {
    const state: GameState = {
      ...pictureGame(),
      grid: emptyGrid(2),
      clues: { rows: [[1], [1]], columns: [[1], [1]] },
    }
    const solved = play(
      state,
      ...click(at(1, 0)),
      ...click(at(0, 1), 'fill', 9000),
    )
    expect(isSolved(solved.grid, solved.clues)).toBe(true)
    expect(solved.endedAt).toBe(9000)
  })

  it('starts a new game and keeps the best times', () => {
    const solved = solve(pictureGame(), 5000)
    const next = play(solved, { type: 'new', size: 10, kind: 'random', seed: 9 })
    expect(next.size).toBe(10)
    expect(next.kind).toBe('random')
    expect(next.endedAt).toBeNull()
    expect(next.best).toEqual(solved.best)
    expect(next.grid).toEqual(emptyGrid(10))
  })
})
