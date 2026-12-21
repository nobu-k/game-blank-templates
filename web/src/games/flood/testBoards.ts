import type { Board, Cell } from './types.ts'

/**
 * Builds a board from a drawing that looks like the screen: the top row comes
 * first, and each number is a color.
 */
export function boardFrom(drawing: string): Board {
  return drawing
    .trim()
    .split('\n')
    .map((line) => line.trim().split(/\s+/).map(Number))
}

/** Draws a board the way `boardFrom` reads it. */
export function draw(board: Board): string {
  return board.map((squares) => squares.map(String).join(' ')).join('\n')
}

/** A `size` × `size` grid with `#` on every cell in the list and `.` elsewhere. */
export function drawCells(size: number, cells: readonly Cell[]): string {
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) =>
      cells.some((cell) => cell.col === col && cell.row === row) ? '#' : '.',
    ).join(' '),
  ).join('\n')
}

/** What the numbers in a drawing mean. */
export const KEY = '0 red, 1 yellow, 2 blue,\n3 green, 4 purple, 5 white'
