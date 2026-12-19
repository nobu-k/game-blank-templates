import { describe, expect, it } from 'vitest'
import { countTiles, groupAt, hasMoves, isRemovable } from './game.ts'
import {
  createBoard,
  gameReducer,
  removeTiles,
  startGame,
} from './gameState.ts'
import { boardFrom, draw } from './testBoards.ts'
import { COLS, ROWS } from './types.ts'

const noBest = { 3: 0, 4: 0, 5: 0 }
const bottomLeft = { col: 0, row: 0 }

const twoMoves = boardFrom(`
  0 0 0
  1 1 1
`)

describe('createBoard', () => {
  it('fills the board with uniquely identified tiles of the given colors', () => {
    const tiles = createBoard(3).flat()
    expect(tiles).toHaveLength(COLS * ROWS)
    expect(new Set(tiles.map((tile) => tile.id)).size).toBe(COLS * ROWS)
    expect(new Set(tiles.map((tile) => tile.color))).toEqual(new Set([0, 1, 2]))
  })
})

describe('removeTiles', () => {
  it('drops the tiles above and closes up the columns', () => {
    const board = boardFrom(`
      1 . 2
      0 0 0
    `)
    const next = removeTiles(board, groupAt(board, { col: 1, row: 0 }))
    expect(draw(next)).toBe('1 2')
  })

  it('keeps every tile accounted for through a whole random game', () => {
    let board = createBoard(4)
    while (hasMoves(board)) {
      const group = board
        .flatMap((column, col) =>
          column.map((_, row) => groupAt(board, { col, row })),
        )
        .find(isRemovable)!
      const next = removeTiles(board, group)
      expect(countTiles(next)).toBe(countTiles(board) - group.length)
      expect(next.every((column) => column.length > 0)).toBe(true)
      board = next
    }
  })
})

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
