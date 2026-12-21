/**
 * The logic of Nonogram as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { FILL_CHANCE } from './types.ts'
import type { Cell, Clue, Clues, Grid, Line, Mark } from './types.ts'

/** The mark at `cell`, or 'empty' for a cell off the grid. */
export function cellAt(grid: Grid, { col, row }: Cell): Mark {
  return grid[row]?.[col] ?? 'empty'
}

/** What a click makes of a mark: empty, filled, crossed out, empty again. */
export function nextMark(mark: Mark): Mark {
  if (mark === 'empty') return 'filled'
  if (mark === 'filled') return 'crossed'
  return 'empty'
}

/** The marks of one row, from left to right. */
export function rowOf(grid: Grid, row: number): Line {
  return grid[row]
}

/** The marks of one column, from top to bottom. */
export function columnOf(grid: Grid, col: number): Line {
  return grid.map((line) => line[col])
}

/** The lengths of the runs of filled squares in a line, in order. */
export function runsOf(line: Line): number[] {
  const runs: number[] = []
  let run = 0
  for (const mark of line) {
    if (mark === 'filled') {
      run += 1
    } else if (run > 0) {
      runs.push(run)
      run = 0
    }
  }
  if (run > 0) runs.push(run)
  return runs
}

/** Whether the filled squares of a line make exactly the runs of its clue. */
export function lineDone(line: Line, clue: Clue): boolean {
  const runs = runsOf(line)
  return (
    runs.length === clue.length &&
    runs.every((run, index) => run === clue[index])
  )
}

/** Whether every row and every column matches its clue. */
export function isSolved(grid: Grid, clues: Clues): boolean {
  return (
    clues.rows.every((clue, row) => lineDone(rowOf(grid, row), clue)) &&
    clues.columns.every((clue, col) => lineDone(columnOf(grid, col), clue))
  )
}

/**
 * The cells of a straight line from `from` to `to`. It stays in the row of
 * `from` if `to` is further sideways than up or down, and in its column if not.
 */
export function paintLine(from: Cell, to: Cell): Cell[] {
  const cells: Cell[] = []
  if (Math.abs(to.col - from.col) >= Math.abs(to.row - from.row)) {
    const last = Math.max(from.col, to.col)
    for (let col = Math.min(from.col, to.col); col <= last; col++) {
      cells.push({ col, row: from.row })
    }
  } else {
    const last = Math.max(from.row, to.row)
    for (let row = Math.min(from.row, to.row); row <= last; row++) {
      cells.push({ col: from.col, row })
    }
  }
  return cells
}

/** A grid of random squares, each filled with a chance of FILL_CHANCE. */
export function randomPicture(
  size: number,
  random: () => number = Math.random,
): Grid {
  return Array.from({ length: size }, () =>
    Array.from({ length: size }, (): Mark =>
      random() < FILL_CHANCE ? 'filled' : 'empty',
    ),
  )
}
