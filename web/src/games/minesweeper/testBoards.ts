import type { Board, Cell, Square } from './types.ts'

/**
 * How boards are drawn in tests and in the checks of learning mode. Each
 * square is one character.
 */
export const KEY = [
  '.    covered square',
  '*    covered mine',
  'F    flag on a mine',
  'f    flag, but no mine under it',
  '0-8  revealed square, with its number',
  'X    revealed mine',
].join('\n')

const SQUARES: Record<string, Square> = {
  '.': { isMine: false, isRevealed: false, isFlagged: false },
  '*': { isMine: true, isRevealed: false, isFlagged: false },
  F: { isMine: true, isRevealed: false, isFlagged: true },
  f: { isMine: false, isRevealed: false, isFlagged: true },
  X: { isMine: true, isRevealed: true, isFlagged: false },
}
const REVEALED: Square = { isMine: false, isRevealed: true, isFlagged: false }

/**
 * Builds a board from a drawing that looks like the screen, in the characters
 * of `KEY`. The number on a revealed square doesn't matter: any digit will do.
 */
export function boardFrom(drawing: string): Board {
  return drawing
    .trim()
    .split('\n')
    .map((line) =>
      line
        .trim()
        .split(/\s+/)
        .map((char) => ({ ...(SQUARES[char] ?? REVEALED) })),
    )
}

function minesAround(board: Board, { col, row }: Cell): number {
  let count = 0
  for (let r = row - 1; r <= row + 1; r++) {
    for (let c = col - 1; c <= col + 1; c++) {
      if ((c !== col || r !== row) && board[r]?.[c]?.isMine) count++
    }
  }
  return count
}

function drawSquare(board: Board, square: Square, cell: Cell): string {
  if (square.isRevealed) {
    return square.isMine ? 'X' : String(minesAround(board, cell))
  }
  if (square.isFlagged) return square.isMine ? 'F' : 'f'
  return square.isMine ? '*' : '.'
}

/** Draws a board the way `boardFrom` reads it. */
export function draw(board: Board): string {
  return board
    .map((squares, row) =>
      squares
        .map((square, col) => drawSquare(board, square, { col, row }))
        .join(' '),
    )
    .join('\n')
}

/** Draws only where the cells are, as `*`, on a board of `size` × `size`. */
export function drawCells(size: number, cells: readonly Cell[]): string {
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) =>
      cells.some((cell) => cell.col === col && cell.row === row) ? '*' : '.',
    ).join(' '),
  ).join('\n')
}
