/**
 * Step 2: list every line
 *
 * Return all the lines that can be drawn on a board of `size` × `size`
 * boxes. A board of 2 × 2 boxes has 3 × 3 dots and 12 lines:
 *
 *     ·───·───·      6 lines across: 2 in each of the 3 rows of dots.
 *     │   │   │
 *     ·───·───·      6 lines down: 3 in each of the 2 rows of boxes.
 *     │   │   │
 *     ·───·───·
 *
 * So there are `size + 1` rows of lines across, with `size` lines in each.
 * And there are `size` rows of lines down, with `size + 1` lines in each.
 *
 * Make an empty list, fill it with loops and return it. Add each line as an
 * object, such as `lines.push({ dir: 'across', col, row })`. (`{ col, row }`
 * is short for `{ col: col, row: row }`.) The order of the lines doesn't
 * matter.
 *
 * The page draws a faint guide for each line in this list, and the computer
 * picks its lines from it. Right now the list is empty, so there are no
 * guides, and the computer can't find a line to draw.
 */
import type { Line } from '../../src/games/dotsandboxes/types.ts'

export function allLines(size: number): Line[] {
  // TODO: replace this line.
  return []
}
