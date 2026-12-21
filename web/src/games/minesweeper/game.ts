/**
 * The logic of Minesweeper as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Board, Cell } from './types.ts'

/** The board with the square at `cell` revealed, unless it has a flag. */
export function reveal(board: Board, cell: Cell): Board {
  return board.map((squares, row) =>
    squares.map((square, col) =>
      col === cell.col && row === cell.row && !square.isFlagged
        ? { ...square, isRevealed: true }
        : square,
    ),
  )
}

/** The up to eight cells around `cell` on a board of `size` × `size` squares. */
export function neighborsOf({ col, row }: Cell, size: number): Cell[] {
  const neighbors: Cell[] = []
  for (let r = row - 1; r <= row + 1; r++) {
    for (let c = col - 1; c <= col + 1; c++) {
      const isOnBoard = c >= 0 && c < size && r >= 0 && r < size
      const isItself = c === col && r === row
      if (isOnBoard && !isItself) neighbors.push({ col: c, row: r })
    }
  }
  return neighbors
}

/** `count` different cells at random, none of them on or next to `safeCell`. */
export function placeMines(
  size: number,
  count: number,
  safeCell: Cell,
  random: () => number = Math.random,
): Cell[] {
  const free: Cell[] = []
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      const isNearSafeCell =
        Math.abs(col - safeCell.col) <= 1 && Math.abs(row - safeCell.row) <= 1
      if (!isNearSafeCell) free.push({ col, row })
    }
  }
  const mines: Cell[] = []
  while (mines.length < count && free.length > 0) {
    const index = Math.floor(random() * free.length)
    mines.push(free[index])
    free.splice(index, 1)
  }
  return mines
}

/** How many of the squares around `cell` have a mine. */
export function countMinesAround(board: Board, cell: Cell): number {
  return neighborsOf(cell, board.length).filter(
    ({ col, row }) => board[row][col].isMine,
  ).length
}

/**
 * Reveals the square at `cell`. If no mines touch it, reveals its neighbors
 * the same way, so a whole area without mines opens at once.
 */
export function revealArea(board: Board, cell: Cell): Board {
  const square = board[cell.row][cell.col]
  if (square.isRevealed || square.isFlagged) return board

  let next = reveal(board, cell)
  if (square.isMine || countMinesAround(board, cell) > 0) return next
  for (const neighbor of neighborsOf(cell, board.length)) {
    next = revealArea(next, neighbor)
  }
  return next
}

/** Puts a flag on a covered square, or takes it away again. */
export function toggleFlag(board: Board, cell: Cell): Board {
  return board.map((squares, row) =>
    squares.map((square, col) =>
      col === cell.col && row === cell.row && !square.isRevealed
        ? { ...square, isFlagged: !square.isFlagged }
        : square,
    ),
  )
}

/** The number of mines minus the number of flags. */
export function minesLeft(board: Board, mineCount: number): number {
  const flags = board.flat().filter((square) => square.isFlagged).length
  return mineCount - flags
}

/** Whether every square without a mine is revealed. */
export function isWon(board: Board): boolean {
  return board.flat().every((square) => square.isMine || square.isRevealed)
}

/** The board with every mine revealed, except the ones under a flag. */
export function revealMines(board: Board): Board {
  return board.map((squares) =>
    squares.map((square) =>
      square.isMine && !square.isFlagged
        ? { ...square, isRevealed: true }
        : square,
    ),
  )
}

/**
 * Clicking a revealed number: once as many flags as its number surround it,
 * reveals all its other neighbors.
 */
export function chord(board: Board, cell: Cell): Board {
  const neighbors = neighborsOf(cell, board.length)
  const flags = neighbors.filter(({ col, row }) => board[row][col].isFlagged)
  if (!board[cell.row][cell.col].isRevealed) return board
  if (flags.length !== countMinesAround(board, cell)) return board

  let next = board
  for (const neighbor of neighbors) {
    next = revealArea(next, neighbor)
  }
  return next
}
