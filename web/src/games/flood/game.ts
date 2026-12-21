/**
 * The logic of Flood as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { COLORS, CORNER } from './types.ts'
import type { Board, Cell } from './types.ts'

/** The color of the square at `cell`, a number from 0 to 5. */
export function colorAt(board: Board, { col, row }: Cell): number {
  return board[row][col]
}

/** The up to four cells that share an edge with this one on a `size` × `size` board. */
export function neighborsOf({ col, row }: Cell, size: number): Cell[] {
  return [
    { col: col - 1, row },
    { col: col + 1, row },
    { col, row: row - 1 },
    { col, row: row + 1 },
  ].filter(
    (cell) =>
      cell.col >= 0 && cell.row >= 0 && cell.col < size && cell.row < size,
  )
}

/** A new board on which every cell in `cells` has the color `color`. */
export function recolor(
  board: Board,
  cells: readonly Cell[],
  color: number,
): Board {
  const next = board.map((squares) => [...squares])
  for (const { col, row } of cells) {
    next[row][col] = color
  }
  return next
}

/**
 * The player's region: the top-left square and every square that can be
 * reached from it through neighbors of the same color.
 */
export function region(board: Board): Cell[] {
  const color = colorAt(board, CORNER)
  const cells: Cell[] = []

  function visit(cell: Cell) {
    if (colorAt(board, cell) !== color) return
    if (cells.some((each) => each.col === cell.col && each.row === cell.row)) {
      return
    }
    cells.push(cell)
    for (const neighbor of neighborsOf(cell, board.length)) {
      visit(neighbor)
    }
  }

  visit(CORNER)
  return cells
}

/** Whether every square has the same color: then the game is won. */
export function isOneColor(board: Board): boolean {
  return board.flat().every((color) => color === colorAt(board, CORNER))
}

export function movesLeft(moves: number, limit: number): number {
  return limit - moves
}

/** How many squares the region would have after picking `color`. */
export function regionSizeAfter(board: Board, color: number): number {
  return region(recolor(board, region(board), color)).length
}

/** The color that grows the region the most. On a tie, the lowest number. */
export function bestColor(board: Board): number {
  let best = 0
  let bestSize = regionSizeAfter(board, 0)
  for (let color = 1; color < COLORS; color++) {
    const size = regionSizeAfter(board, color)
    if (size > bestSize) {
      best = color
      bestSize = size
    }
  }
  return best
}

/** A `size` × `size` board of random colors, filled row by row from the top. */
export function randomBoard(
  size: number,
  colors: number,
  random: () => number = Math.random,
): Board {
  return Array.from({ length: size }, () =>
    Array.from({ length: size }, () => Math.floor(random() * colors)),
  )
}
