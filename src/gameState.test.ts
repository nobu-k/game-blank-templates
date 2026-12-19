import { describe, expect, it } from 'vitest'
import { gameReducer, startGame } from './gameState.ts'
import { boardFrom } from './testBoards.ts'

const noBest = { 3: 0, 4: 0, 5: 0 }
const bottomLeft = { col: 0, row: 0 }

const twoMoves = boardFrom(`
  0 0 0
  1 1 1
`)

describe('gameReducer', () => {
  it('scores a removal and ignores single tiles', () => {
    const start = startGame(3, boardFrom('0 0 0 0 1 2'), noBest)
    const next = gameReducer(start, { type: 'remove', cell: bottomLeft })
    expect(next.present.score).toBe(4)
    expect(gameReducer(next, { type: 'remove', cell: bottomLeft })).toBe(next)
  })

  it('adds the bonus and records the best score when the board is cleared', () => {
    const start = startGame(3, twoMoves, noBest)
    const first = gameReducer(start, { type: 'remove', cell: bottomLeft })
    expect(first.best[3]).toBe(0)

    const second = gameReducer(first, { type: 'remove', cell: bottomLeft })
    expect(second.present).toEqual({ board: [], score: 1002, isRecord: true })
    expect(second.best).toEqual({ 3: 1002, 4: 0, 5: 0 })
  })

  it('keeps a higher best score', () => {
    const start = startGame(3, boardFrom('0 0 0'), { ...noBest, 3: 5000 })
    const next = gameReducer(start, { type: 'remove', cell: bottomLeft })
    expect(next.present.isRecord).toBe(false)
    expect(next.best[3]).toBe(5000)
  })

  it('undoes one move at a time and restarts from the first board', () => {
    const start = startGame(3, twoMoves, noBest)
    const first = gameReducer(start, { type: 'remove', cell: bottomLeft })
    const second = gameReducer(first, { type: 'remove', cell: bottomLeft })

    expect(gameReducer(second, { type: 'undo' }).present).toBe(first.present)
    expect(gameReducer(start, { type: 'undo' })).toBe(start)

    const restarted = gameReducer(second, { type: 'restart' })
    expect(restarted.present).toBe(start.present)
    expect(restarted.past).toEqual([])
  })

  it('starts a new game without losing best scores', () => {
    const start = startGame(3, twoMoves, { ...noBest, 3: 42 })
    const next = gameReducer(start, { type: 'new', colors: 5, board: twoMoves })
    expect(next.colors).toBe(5)
    expect(next.best[3]).toBe(42)
  })
})
