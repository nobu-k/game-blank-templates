/**
 * Step 5: eat
 *
 * The snake eats the food when its head is on the same cell as the food. To
 * find out, the game asks this function.
 *
 * Return `true` if `a` and `b` are in the same column and the same row.
 *
 * Careful: `a === b` doesn't work here. For objects, === asks whether they are
 * the very same object, not whether they look the same, and the head and the
 * food are two different objects.
 *
 * Right now this always says no, so the snake slides right over the food.
 */
import type { Cell } from '../../src/games/snake/types.ts'

export function sameCell(a: Cell, b: Cell): boolean {
  // TODO: replace this line.
  return false
}
