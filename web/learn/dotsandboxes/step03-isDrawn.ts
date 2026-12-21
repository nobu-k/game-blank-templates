/**
 * Step 3: draw every line only once
 *
 * `lines` is the list of lines drawn so far. Return true if `line` is one of
 * them, and false if it isn't.
 *
 * Careful: `lines.includes(line)` doesn't work here. Two objects with the same
 * contents are still two different objects, and `includes` only finds the
 * very same object. Compare the three parts instead: `dir`, `col` and `row`.
 *
 *     { dir: 'across', col: 1, row: 0 } and { dir: 'across', col: 1, row: 0 }
 *         are the same line.
 *     { dir: 'across', col: 1, row: 0 } and { dir: 'down', col: 1, row: 0 }
 *         are not: one goes to the right of the dot, the other down.
 *
 * Right now this always says false. So you can draw a line where there is
 * one already, and the computer sometimes picks a line that's drawn.
 */
import type { Line } from '../../src/games/dotsandboxes/types.ts'

export function isDrawn(lines: readonly Line[], line: Line): boolean {
  // TODO: replace this line.
  return false
}
