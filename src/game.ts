/** The rules of SameGame, as pure functions. */

export const COLS = 15
export const ROWS = 10
export const CLEAR_BONUS = 1000

export const COLOR_COUNTS = [3, 4, 5] as const
export type ColorCount = (typeof COLOR_COUNTS)[number]

export interface Tile {
  readonly id: number
  readonly color: number
}

/**
 * Columns from left to right, each listing its tiles from bottom to top.
 * Empty columns are never stored, so removing tiles from the arrays is all it
 * takes to make the rest fall down and close up to the left.
 */
export type Board = readonly (readonly Tile[])[]

/** A position on the board; row 0 is the bottom row. */
export interface Cell {
  readonly col: number
  readonly row: number
}

export function createBoard(
  colors: ColorCount,
  random: () => number = Math.random,
): Board {
  return Array.from({ length: COLS }, (_, col) =>
    Array.from({ length: ROWS }, (_, row) => ({
      id: col * ROWS + row,
      color: Math.floor(random() * colors),
    })),
  )
}

export function tileAt(board: Board, { col, row }: Cell): Tile | undefined {
  return board[col]?.[row]
}

/** Every tile connected to the one at `cell` by color, itself included. */
export function groupAt(board: Board, cell: Cell): Tile[] {
  const start = tileAt(board, cell)
  if (!start) return []

  const group = new Set<Tile>()
  const pending: Cell[] = [cell]
  for (let next = pending.pop(); next; next = pending.pop()) {
    const tile = tileAt(board, next)
    if (!tile || tile.color !== start.color || group.has(tile)) continue
    group.add(tile)
    const { col, row } = next
    pending.push(
      { col: col - 1, row },
      { col: col + 1, row },
      { col, row: row - 1 },
      { col, row: row + 1 },
    )
  }
  return [...group]
}

export function isRemovable(group: readonly Tile[]): boolean {
  return group.length >= 2
}

/** Points for removing a group of `size` tiles. */
export function groupScore(size: number): number {
  return size < 2 ? 0 : (size - 2) ** 2
}

export function removeTiles(board: Board, tiles: readonly Tile[]): Board {
  const removed = new Set(tiles.map((tile) => tile.id))
  return board
    .map((column) => column.filter((tile) => !removed.has(tile.id)))
    .filter((column) => column.length > 0)
}

export function hasMoves(board: Board): boolean {
  return board.some((column, col) =>
    column.some(
      ({ color }, row) =>
        column[row + 1]?.color === color ||
        board[col + 1]?.[row]?.color === color,
    ),
  )
}

export function countTiles(board: Board): number {
  return board.reduce((total, column) => total + column.length, 0)
}

/** The closest occupied cell, looking sideways first and then down. */
export function clampCell(board: Board, { col, row }: Cell): Cell {
  const clampedCol = Math.max(0, Math.min(col, board.length - 1))
  const height = board[clampedCol]?.length ?? 0
  return {
    col: clampedCol,
    row: Math.max(0, Math.min(row, height - 1)),
  }
}
