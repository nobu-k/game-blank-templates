/**
 * Step 3: keep pieces in the well
 *
 * Before every move, the game asks this function whether the piece could be
 * on the cells it would move to. Return true if every one of `cells` is
 * inside the well and empty, and false if even one isn't.
 *
 * The well is a list of 20 rows, top row first, and each row is a list of 10
 * squares. `well[row][col]` is null for an empty square, or the letter of the
 * shape whose block landed there, such as 'T'.
 *
 * A cell is inside the well if its col is from 0 to COLS - 1 and its row from
 * 0 to ROWS - 1. Check that before you look in the well: `well[-1]` and
 * `well[20]` don't exist, and reading a square from them crashes.
 *
 * Right now this only checks the floor, so pieces slide out through the
 * walls.
 */
import { COLS, ROWS } from '../../src/games/blocks/types.ts'
import type { Cell, Well } from '../../src/games/blocks/types.ts'

export function fits(well: Well, cells: readonly Cell[]): boolean {
  // TODO: check the walls, the top and the squares of the well too.
  return cells.every((cell) => cell.row < ROWS)
}
