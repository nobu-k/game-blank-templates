/**
 * Step 4: count the mines around a square
 *
 * Every revealed square shows a number, and right now that's how many
 * neighbors it has. Return how many of them have a mine instead.
 *
 * Your `neighborsOf` finds the neighbors. A board has as many rows as columns,
 * so `board.length` is its size. The square at `cell` itself doesn't count,
 * even if it has a mine.
 */
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'
import { neighborsOf } from './step02-neighborsOf.ts'

export function countMinesAround(board: Board, cell: Cell): number {
  // TODO: count only the neighbors with a mine.
  return neighborsOf(cell, board.length).length
}
