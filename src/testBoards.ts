import type { Board, Tile } from './game.ts'

/** Builds a board from a drawing: top row first, `.` for an empty cell. */
export function boardFrom(drawing: string): Board {
  const rows = drawing
    .trim()
    .split('\n')
    .map((line) => line.trim().split(/\s+/))
    .reverse()
  let id = 0
  return rows[0].map((_, col) =>
    rows
      .filter((row) => row[col] !== '.')
      .map((row): Tile => ({ id: id++, color: Number(row[col]) })),
  )
}

/** The colors of each column, bottom to top, for comparing boards. */
export function show(board: Board): string {
  return board
    .map((column) => column.map((tile) => tile.color).join(''))
    .join(' | ')
}
