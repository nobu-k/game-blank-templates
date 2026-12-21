import type { Board, Tile } from './types.ts'

/**
 * Builds a board from a drawing that looks like the screen: the top row comes
 * first, each number is a color and `.` is an empty cell.
 */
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

/** Draws a board the way `boardFrom` reads it, or just some of its tiles. */
export function draw(
  board: Board,
  tiles: readonly Tile[] = board.flat(),
): string {
  const height = Math.max(0, ...board.map((column) => column.length))
  return Array.from({ length: height }, (_, fromTop) =>
    board
      .map((column) => {
        const tile = column[height - 1 - fromTop]
        return tile && tiles.includes(tile) ? tile.color : '.'
      })
      .join(' '),
  ).join('\n')
}
