import { describe, expect, it } from 'vitest'
import { anyJumpLeft, pegAt, pegsLeft, ratingFor } from './game.ts'
import {
  createBoard,
  currentBoard,
  gameReducer,
  startGame,
} from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import { CENTER } from './types.ts'
import type { Cell, GameState } from './types.ts'

/** A game that ends with one peg in the center: [from, to], each [col, row]. */
const PERFECT: [number, number][][] = [
  [[3, 1], [3, 3]], [[1, 2], [3, 2]], [[2, 0], [2, 2]], [[4, 0], [2, 0]],
  [[3, 2], [1, 2]], [[0, 2], [2, 2]], [[4, 2], [4, 0]], [[6, 2], [4, 2]],
  [[2, 3], [2, 1]], [[2, 0], [2, 2]], [[0, 3], [2, 3]], [[2, 3], [2, 1]],
  [[4, 3], [2, 3]], [[6, 3], [4, 3]], [[4, 3], [4, 1]], [[4, 0], [4, 2]],
  [[2, 4], [2, 2]], [[2, 1], [2, 3]], [[0, 4], [2, 4]], [[3, 4], [1, 4]],
  [[4, 5], [4, 3]], [[6, 4], [4, 4]], [[2, 6], [2, 4]], [[2, 3], [2, 5]],
  [[4, 6], [2, 6]], [[2, 6], [2, 4]], [[1, 4], [3, 4]], [[3, 4], [5, 4]],
  [[4, 2], [4, 4]], [[5, 4], [3, 4]], [[3, 5], [3, 3]],
]

const cell = ([col, row]: number[]): Cell => ({ col, row })

function play(state: GameState, moves: [number, number][][]): GameState {
  return moves.reduce(
    (each, [from, to]) =>
      gameReducer(each, { type: 'jump', from: cell(from), to: cell(to) }),
    state,
  )
}

const run = (state: GameState, ...actions: GameAction[]) =>
  actions.reduce(gameReducer, state)

describe('createBoard', () => {
  it('puts a peg in every hole of the cross but the center', () => {
    expect(draw(createBoard())).toBe(
      [
        '    o o o',
        '    o o o',
        'o o o o o o o',
        'o o o . o o o',
        'o o o o o o o',
        '    o o o',
        '    o o o',
      ].join('\n'),
    )
    expect(pegsLeft(createBoard())).toBe(32)
  })
})

describe('gameReducer', () => {
  const start = startGame(null)

  it('picks a peg, and lets go of it on a hole it cannot jump to', () => {
    const picked = run(start, { type: 'pick', cell: { col: 3, row: 1 } })
    expect(picked.picked).toEqual({ col: 3, row: 1 })
    expect(run(picked, { type: 'pick', cell: { col: 3, row: 1 } })).toBe(picked)
    expect(run(picked, { type: 'pick', cell: { col: 3, row: 5 } }).picked).toEqual(
      { col: 3, row: 5 },
    )
    expect(run(picked, { type: 'letGo' }).picked).toBe(null)
    expect(run(picked, { type: 'pick', cell: { col: 0, row: 0 } }).picked).toBe(null)
    expect(run(start, { type: 'pick', cell: CENTER })).toBe(start)
  })

  it('jumps the picked peg to a hole it can reach, and nowhere else', () => {
    const picked = run(start, { type: 'pick', cell: { col: 5, row: 3 } })
    const next = run(picked, { type: 'pick', cell: CENTER })
    expect(next.history).toHaveLength(2)
    expect(pegAt(currentBoard(next), CENTER)).toBe(true)
    expect(pegAt(currentBoard(next), { col: 4, row: 3 })).toBe(false)

    const far = run(start, { type: 'pick', cell: { col: 3, row: 0 } })
    const missed = run(far, { type: 'pick', cell: CENTER })
    expect(missed.history).toBe(far.history)
    expect(missed.picked).toBe(null)
    expect(
      run(start, { type: 'jump', from: { col: 3, row: 0 }, to: CENTER }),
    ).toBe(start)
  })

  it('keeps a peg picked while it can jump on', () => {
    const board = boardFrom(`
          . . .
          . . .
      . . . . . . .
      . . o o . o .
      . . . . . . .
          . . .
          . . .
    `)
    const state = { ...start, history: [board] }
    const next = run(state, {
      type: 'jump',
      from: { col: 2, row: 3 },
      to: { col: 4, row: 3 },
    })
    expect(next.picked).toEqual({ col: 4, row: 3 })
    const last = run(next, { type: 'pick', cell: { col: 6, row: 3 } })
    expect(pegsLeft(currentBoard(last))).toBe(1)
    expect(last.picked).toBe(null)
  })

  it('plays a whole game to one peg in the center, and remembers it', () => {
    const end = play(start, PERFECT)
    expect(end.history).toHaveLength(32)
    expect(pegsLeft(currentBoard(end))).toBe(1)
    expect(pegAt(currentBoard(end), CENTER)).toBe(true)
    expect(anyJumpLeft(currentBoard(end))).toBe(false)
    expect(end.best).toBe(1)
    expect(end.isRecord).toBe(true)
    expect(ratingFor(1, true)).toBe('Perfect!')
    expect(run(end, { type: 'pick', cell: CENTER })).toBe(end)
  })

  it('keeps a better best, and records a better one', () => {
    const stuck = [
      [[3, 1], [3, 3]], [[3, 4], [3, 2]], [[3, 6], [3, 4]],
    ] as [number, number][][]
    const early = play(startGame(1), stuck)
    expect(early.best).toBe(1)
    expect(early.isRecord).toBe(false)
  })

  it('undoes one jump at a time, and restarts from the first board', () => {
    const three = play(start, PERFECT.slice(0, 3))
    const undone = run(three, { type: 'undo' })
    expect(undone.history).toEqual(three.history.slice(0, 3))
    expect(run(start, { type: 'undo' })).toBe(start)

    const restarted = run(three, { type: 'restart' })
    expect(restarted.history).toEqual([start.history[0]])
    expect(restarted.picked).toBe(null)

    const end = play(start, PERFECT)
    const back = run(end, { type: 'undo' })
    expect(back.isRecord).toBe(false)
    expect(back.best).toBe(1)
  })
})
