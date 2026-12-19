import { describe, expect, it } from 'vitest'
import {
  COLS,
  ROWS,
  clampCell,
  countTiles,
  createBoard,
  groupAt,
  groupScore,
  hasMoves,
  removeTiles,
} from './game.ts'
import { boardFrom, show } from './testBoards.ts'

describe('createBoard', () => {
  it('fills the board with uniquely identified tiles of the given colors', () => {
    const tiles = createBoard(3).flat()
    expect(tiles).toHaveLength(COLS * ROWS)
    expect(new Set(tiles.map((tile) => tile.id)).size).toBe(COLS * ROWS)
    expect(new Set(tiles.map((tile) => tile.color))).toEqual(new Set([0, 1, 2]))
  })
})

describe('groupAt', () => {
  const board = boardFrom(`
    0 1 0
    0 0 1
    1 0 1
  `)

  it('follows edges but not diagonals', () => {
    expect(groupAt(board, { col: 0, row: 2 })).toHaveLength(4)
    expect(groupAt(board, { col: 2, row: 2 })).toHaveLength(1)
    expect(groupAt(board, { col: 2, row: 0 })).toHaveLength(2)
  })

  it('is empty outside the board', () => {
    expect(groupAt(board, { col: -1, row: 0 })).toEqual([])
    expect(groupAt(board, { col: 0, row: 3 })).toEqual([])
  })
})

describe('removeTiles', () => {
  it('drops the tiles above a gap', () => {
    const board = boardFrom(`
      1 2
      0 0
      2 1
    `)
    expect(show(removeTiles(board, groupAt(board, { col: 0, row: 1 })))).toBe(
      show(boardFrom(`
        1 2
        2 1
      `)),
    )
  })

  it('closes up empty columns to the left', () => {
    const board = boardFrom(`
      1 0 2
      2 0 1
    `)
    expect(show(removeTiles(board, groupAt(board, { col: 1, row: 0 })))).toBe(
      show(boardFrom(`
        1 2
        2 1
      `)),
    )
  })
})

describe('groupScore', () => {
  it('is (n - 2)²', () => {
    expect([1, 2, 3, 4, 12].map(groupScore)).toEqual([0, 0, 1, 4, 100])
  })
})

describe('hasMoves', () => {
  it('finds pairs in columns and in rows', () => {
    expect(hasMoves(boardFrom('0 1\n0 2'))).toBe(true)
    expect(hasMoves(boardFrom('0 1\n2 2'))).toBe(true)
  })

  it('is false for singles only and for an empty board', () => {
    expect(hasMoves(boardFrom('0 1\n1 0'))).toBe(false)
    expect(hasMoves([])).toBe(false)
  })
})

describe('clampCell', () => {
  it('moves to an occupied cell', () => {
    const board = boardFrom(`
      0 .
      1 2
    `)
    expect(clampCell(board, { col: 5, row: 1 })).toEqual({ col: 1, row: 0 })
    expect(clampCell(board, { col: -1, row: 9 })).toEqual({ col: 0, row: 1 })
    expect(clampCell([], { col: 3, row: 3 })).toEqual({ col: 0, row: 0 })
  })
})

it('keeps every tile accounted for through a whole random game', () => {
  let board = createBoard(4)
  while (hasMoves(board)) {
    const group = board
      .flatMap((column, col) => column.map((_, row) => groupAt(board, { col, row })))
      .find((candidate) => candidate.length >= 2)!
    const next = removeTiles(board, group)
    expect(countTiles(next)).toBe(countTiles(board) - group.length)
    expect(next.every((column) => column.length > 0)).toBe(true)
    board = next
  }
})
