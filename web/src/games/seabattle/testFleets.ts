/** Fleets and shots for tests and for the checks of learning mode. */
import { SIZE } from './types.ts'
import type { Cell, Direction, Fleet, Ship } from './types.ts'

export const KEY = [
  '.  water',
  'a  a square of ship a (b, c and',
  '   so on for the others)',
  'x  a ship square that was hit',
  'o  a shot that missed',
].join('\n')

export function ship(
  col: number,
  row: number,
  length: number,
  direction: Direction = 'across',
): Ship {
  return { start: { col, row }, length, direction }
}

/**
 * The squares of a ship. Worked out here rather than with game.ts, so that
 * what the checks expect never depends on a learner's code.
 */
export function cellsOf({ start, length, direction }: Ship): Cell[] {
  return Array.from({ length }, (_, i) =>
    direction === 'across'
      ? { col: start.col + i, row: start.row }
      : { col: start.col, row: start.row + i },
  )
}

const has = (cells: readonly Cell[], { col, row }: Cell) =>
  cells.some((each) => each.col === col && each.row === row)

/** The grid with a character for every cell, and numbers along the edges. */
export function drawGrid(charAt: (cell: Cell) => string): string {
  const numbers = Array.from({ length: SIZE }, (_, index) => index)
  return [
    `  ${numbers.join(' ')}`,
    ...numbers.map(
      (row) => `${row} ${numbers.map((col) => charAt({ col, row })).join(' ')}`,
    ),
  ].join('\n')
}

/**
 * Draws a fleet and the shots at it, in the characters of `KEY`, and the
 * `marked` cells as `*`.
 */
export function drawSea(
  fleet: Fleet,
  shots: readonly Cell[] = [],
  marked: readonly Cell[] = [],
): string {
  return drawGrid((cell) => {
    if (has(marked, cell)) return '*'
    const index = fleet.findIndex((each) => has(cellsOf(each), cell))
    if (index === -1) return has(shots, cell) ? 'o' : '.'
    return has(shots, cell) ? 'x' : 'abcdefghij'[index]
  })
}

/** Draws only where the cells are, as `*`. */
export function drawCells(cells: readonly Cell[]): string {
  return drawGrid((cell) => (has(cells, cell) ? '*' : '.'))
}

/** What is wrong with a fleet: overlapping, touching or off the grid. */
export function fleetProblems(fleet: Fleet): string[] {
  const problems: string[] = []
  fleet.forEach((each, index) => {
    const cells = cellsOf(each)
    if (
      cells.some(
        ({ col, row }) => col < 0 || row < 0 || col >= SIZE || row >= SIZE,
      )
    ) {
      problems.push(`ship ${index + 1} is off the grid`)
    }
    fleet.slice(0, index).forEach((other, before) => {
      const isClose = cellsOf(other).some((taken) =>
        cells.some(
          (cell) =>
            Math.abs(cell.col - taken.col) <= 1 &&
            Math.abs(cell.row - taken.row) <= 1,
        ),
      )
      if (isClose) problems.push(`ships ${before + 1} and ${index + 1} touch`)
    })
  })
  return problems
}
