/** Words for lines of four, for the text on the page. */
import { ROWS } from './types.ts'
import type { Cell } from './types.ts'

const ROW_NAMES = [
  'the bottom row',
  'the second row',
  'the third row',
  'the fourth row',
  'the fifth row',
  'the top row',
]

/** Such as "across the bottom row" for four cells in row 5. */
export function lineName(cells: readonly Cell[]): string {
  const [first, second] = cells
  if (!first || !second) return 'in a row'
  if (first.row === second.row) {
    return `across ${ROW_NAMES[ROWS - 1 - first.row] ?? 'a row'}`
  }
  if (first.col === second.col) return `stacked in column ${first.col + 1}`
  const rises = (second.col - first.col) * (second.row - first.row) < 0
  return `diagonally, ${rises ? 'up' : 'down'} to the right`
}
