/** The outline of a ship, drawn in squares 10 units wide. */
import { SIZE } from './types.ts'
import type { Cell } from './types.ts'

/** The cells that are on the grid. Learners' code may make others. */
export function onGrid(cells: readonly Cell[]): Cell[] {
  return cells.filter(
    (cell) =>
      Number.isInteger(cell?.col) &&
      Number.isInteger(cell?.row) &&
      cell.col >= 0 &&
      cell.col < SIZE &&
      cell.row >= 0 &&
      cell.row < SIZE,
  )
}

/**
 * The outline of a ship over these squares, with its bow at the right or
 * bottom end. Squares off the grid are left out.
 */
export function hullPath(cells: readonly Cell[]): string {
  const visible = onGrid(cells)
  if (visible.length === 0) return ''
  const cols = visible.map((cell) => cell.col)
  const rows = visible.map((cell) => cell.row)
  const [left, right] = [Math.min(...cols), Math.max(...cols) + 1]
  const [top, bottom] = [Math.min(...rows), Math.max(...rows) + 1]
  const isAcross = right - left >= bottom - top

  // u runs along the ship, v across it.
  const [u0, u1] = isAcross ? [left, right] : [top, bottom]
  const [v0, v1] = isAcross ? [top, bottom] : [left, right]
  const a = u0 * 10 + 1.2
  const b = u1 * 10 - 1.2
  const mid = ((v0 + v1) / 2) * 10
  const half = (v1 - v0) * 10 * 0.34
  const point = (u: number, v: number) => {
    const [x, y] = isAcross ? [u, v] : [v, u]
    return `${+x.toFixed(2)} ${+y.toFixed(2)}`
  }
  return [
    `M${point(a + 1.8, mid - half)}`,
    `L${point(b - 4.5, mid - half)}`,
    `Q${point(b - 1.2, mid - half)} ${point(b, mid)}`,
    `Q${point(b - 1.2, mid + half)} ${point(b - 4.5, mid + half)}`,
    `L${point(a + 1.8, mid + half)}`,
    `Q${point(a, mid + half)} ${point(a, mid + half - 1.8)}`,
    `L${point(a, mid - half + 1.8)}`,
    `Q${point(a, mid - half)} ${point(a + 1.8, mid - half)}Z`,
  ].join('')
}
