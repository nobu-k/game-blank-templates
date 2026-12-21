/**
 * Step 5: spot four in a row
 *
 * Four in a row can run across, down or diagonally. To check one, start at a
 * cell and take three steps in a direction. A direction says how far one
 * step goes: { col: 1, row: 0 } is one column to the right, { col: 0, row: 1 }
 * one row down, and { col: 1, row: -1 } diagonally up to the right.
 *
 *        0 1 2 3 4 5 6
 *     0  . . . . . . .
 *     1  . . . . . . .     From start { col: 0, row: 5 } in direction
 *     2  . . . R . . .     { col: 1, row: -1 }, the cells are
 *     3  . . R Y . . .     { col: 0, row: 5 }, { col: 1, row: 4 },
 *     4  . R Y Y . . .     { col: 2, row: 3 } and { col: 3, row: 2 }.
 *     5  R Y Y R . . .     They all hold 'red', so return those four.
 *
 * If the four cells all hold the same disc, return them in a list, from
 * `start` on. If they don't, return an empty list. Watch out for two things:
 *
 *   - Four empty spaces are all the same too (null), but they aren't four
 *     in a row.
 *   - The line can run off the board. Below the bottom row, board[row] is
 *     undefined, and reading [col] from undefined crashes.
 *
 * The page asks this about every cell and direction, and lights up the
 * cells it gets back. Right now the list is always empty, so nothing lights
 * up.
 */
import type {
  Board,
  Cell,
  Direction,
} from '../../src/games/fourinarow/types.ts'

export function lineOfFour(
  board: Board,
  start: Cell,
  direction: Direction,
): Cell[] {
  // TODO: replace this line.
  return []
}
