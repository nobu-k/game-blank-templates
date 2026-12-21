/**
 * The logic of Sudoku as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Grid, Marks, Single } from './types.ts'

/** The row of a cell, from 0 at the top to 8 at the bottom. */
export function rowOf(cell: number): number {
  return Math.floor(cell / 9)
}

/** The column of a cell, from 0 on the left to 8 on the right. */
export function colOf(cell: number): number {
  return cell % 9
}

/** The 3 × 3 box of a cell, numbered row by row like the cells: 0 1 2, 3 4 5, 6 7 8. */
export function boxOf(cell: number): number {
  return Math.floor(rowOf(cell) / 3) * 3 + Math.floor(colOf(cell) / 3)
}

/** A new grid with `value` in `cell`. A 0 empties the cell. */
export function setValue(grid: Grid, cell: number, value: number): Grid {
  const next = [...grid]
  next[cell] = value
  return next
}

/** The pencil marks with `digit` added, or taken out if it's there already. */
export function toggleMark(marks: Marks, digit: number): Marks {
  return marks.includes(digit)
    ? marks.filter((mark) => mark !== digit)
    : [...marks, digit]
}

/** The 20 other cells in the same row, column or box. */
export function peers(cell: number): number[] {
  const result: number[] = []
  for (let other = 0; other < 81; other++) {
    if (
      other !== cell &&
      (rowOf(other) === rowOf(cell) ||
        colOf(other) === colOf(cell) ||
        boxOf(other) === boxOf(cell))
    ) {
      result.push(other)
    }
  }
  return result
}

/** Every cell whose digit is also in one of its peers. */
export function conflicts(grid: Grid): number[] {
  const result: number[] = []
  for (let cell = 0; cell < 81; cell++) {
    const digit = grid[cell]
    if (digit !== 0 && peers(cell).some((peer) => grid[peer] === digit)) {
      result.push(cell)
    }
  }
  return result
}

/** The digits from 1 to 9 that none of the cell's peers holds. */
export function candidates(grid: Grid, cell: number): number[] {
  const taken = peers(cell).map((peer) => grid[peer])
  return [1, 2, 3, 4, 5, 6, 7, 8, 9].filter((digit) => !taken.includes(digit))
}

/** The first empty cell where only one digit fits, with that digit, or null. */
export function singleCandidate(grid: Grid): Single | null {
  for (let cell = 0; cell < 81; cell++) {
    if (grid[cell] !== 0) continue
    const digits = candidates(grid, cell)
    if (digits.length === 1) return { cell, digit: digits[0] }
  }
  return null
}

/** Whether every cell has a digit and none of them clashes. */
export function isSolved(grid: Grid): boolean {
  return !grid.includes(0) && conflicts(grid).length === 0
}

/**
 * The grid with every empty cell filled in so that nothing clashes, or null
 * if that can't be done. Tries each digit that fits in the first empty cell,
 * and goes back to try the next one when a guess leads to a dead end.
 */
export function solve(grid: Grid): Grid | null {
  const cell = grid.indexOf(0)
  if (cell === -1) return grid
  for (const digit of candidates(grid, cell)) {
    const solved = solve(setValue(grid, cell, digit))
    if (solved) return solved
  }
  return null
}
