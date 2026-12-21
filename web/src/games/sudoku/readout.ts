import { cellAt, positionOf } from './gameState.ts'
import type { GameState } from './types.ts'

function where(cell: number): string {
  const { row, col } = positionOf(cell)
  return `row ${row + 1}, column ${col + 1}`
}

/** The line under the grid: what just happened, or what is in the selected cell. */
export function describe(state: GameState, clashes: ReadonlySet<number>): string {
  const { notice, selected, grid, givens, pencil } = state
  if (state.shown) {
    return 'Here’s the solution. The slanted digits are the ones you didn’t have.'
  }
  if (state.endedAt !== null) return 'Solved! Every row, column and box holds 1 to 9.'

  if (notice) {
    switch (notice.type) {
      case 'hint':
        return `Hint: only ${notice.digit} fits in ${where(notice.cell)}.`
      case 'wrong':
        return `The ${grid[notice.cell]} in ${where(notice.cell)} doesn’t belong there.`
      case 'stuck':
        return 'No empty cell has just one digit that fits. Look for a digit with only one place left in a row, column or box.'
      case 'given':
        return 'That digit came with the puzzle, so it stays.'
      case 'filled':
        return 'Erase the digit first to pencil in marks.'
      case 'noSolution':
        return 'The solver found no solution.'
    }
  }

  if (!selected) return 'Pick a cell, then a digit.'
  const cell = cellAt(selected)
  const place = `Row ${selected.row + 1}, column ${selected.col + 1}`
  const digit = grid[cell]
  if (digit === 0) {
    return pencil ? `${place}. Pencil is on: digits go in as marks.` : `${place} is empty.`
  }
  const source = givens[cell] ? ', from the puzzle' : ''
  const clash = clashes.has(cell) ? `, and it clashes with another ${digit}` : ''
  return `${place}: ${digit}${source}${clash}.`
}
