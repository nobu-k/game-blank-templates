/**
 * The logic of SameGame as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Board, Cell, Column, GameState, Tile } from './types.ts'

/** A random color number from 0 up to, but not including, `colors`. */
export function randomColor(
  colors: number,
  random: () => number = Math.random,
): number {
  return Math.floor(random() * colors)
}

export function tileAt(board: Board, { col, row }: Cell): Tile | undefined {
  return board[col]?.[row]
}

/** The column without `tiles`. Any tiles above them end up further down. */
export function removeFromColumn(
  column: Column,
  tiles: readonly Tile[],
): Column {
  return column.filter((tile) => !tiles.includes(tile))
}

/** The four cells that share an edge with this one, on the board or not. */
export function neighborsOf({ col, row }: Cell): Cell[] {
  return [
    { col: col - 1, row },
    { col: col + 1, row },
    { col, row: row - 1 },
    { col, row: row + 1 },
  ]
}

/** The neighbors whose tile has the same color as the tile at `cell`. */
export function matchingNeighbors(board: Board, cell: Cell): Cell[] {
  const color = tileAt(board, cell)?.color
  return neighborsOf(cell).filter(
    (neighbor) => tileAt(board, neighbor)?.color === color,
  )
}

/** Every tile connected by color to the one at `start`, itself included. */
export function groupAt(board: Board, start: Cell): Tile[] {
  const group = new Set<Tile>()

  function visit(cell: Cell) {
    const tile = tileAt(board, cell)
    if (!tile || group.has(tile)) return
    group.add(tile)
    matchingNeighbors(board, cell).forEach(visit)
  }

  visit(start)
  return [...group]
}

export function isRemovable(group: readonly Tile[]): boolean {
  return group.length >= 2
}

/** The board without its empty columns, so the rest close up to the left. */
export function closeGaps(board: Board): Board {
  return board.filter((column) => column.length > 0)
}

export function countTiles(board: Board): number {
  return board.flat().length
}

/** Points for removing a group of `size` tiles. */
export function groupScore(size: number): number {
  return size < 2 ? 0 : (size - 2) ** 2
}

/** Whether any two neighbors still match. */
export function hasMoves(board: Board): boolean {
  return board.some((column, col) =>
    column.some((_, row) => matchingNeighbors(board, { col, row }).length > 0),
  )
}

/** The closest cell with a tile, looking sideways first and then down. */
export function clampCell(board: Board, cell: Cell): Cell {
  const clamp = (value: number, max: number) =>
    Math.max(0, Math.min(value, max))

  const col = clamp(cell.col, board.length - 1)
  const height = board[col]?.length ?? 0
  return { col, row: clamp(cell.row, height - 1) }
}

/** The state one turn earlier, or the same state if there is none. */
export function undo(state: GameState): GameState {
  const previous = state.past.at(-1)
  if (!previous) return state
  return { ...state, past: state.past.slice(0, -1), present: previous }
}
