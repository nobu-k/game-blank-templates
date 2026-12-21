/**
 * Step 5: find a square in a list
 *
 * Return true if `cells` has a cell with the same column and row as `cell`,
 * and false if not.
 *
 * Why not `cells.includes(cell)`? Because in JavaScript, an object is only
 * equal to itself. Two cells written as `{ col: 4, row: 5 }` are two
 * different objects, so `includes` would say false. Compare the columns and
 * the rows instead.
 *
 * The game keeps a list of the squares each side fired at, and asks this
 * function whether a square is in it. Right now the answer is always no, so
 * you can waste shots on squares you fired at before, and the computer fires
 * at A1 over and over again.
 */
import type { Cell } from '../../src/games/seabattle/types.ts'

export function hasCell(cells: readonly Cell[], cell: Cell): boolean {
  // TODO: replace this line.
  return false
}
