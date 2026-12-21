/**
 * Step 5: find the boxes next to a line
 *
 * Every line is a side of two boxes, except the lines around the edge of the
 * board, which are a side of only one:
 *
 *     ·───·───·
 *     │   │ a │      The line ═══ is the bottom of box a, { col: 1, row: 0 },
 *     ·───·═══·      and the top of box b, { col: 1, row: 1 }.
 *     │   │ b │
 *     ·───·───·      The line at the very top only has box a below it.
 *
 *   - A line across is between the box above it, `{ col, row: row - 1 }`,
 *     and the box below it, `{ col, row }`.
 *   - A line down is between the box on its left, `{ col: col - 1, row }`,
 *     and the box on its right, `{ col, row }`.
 *
 * Return the ones of these two boxes that are on the board: their col and
 * row are 0 or more, and less than `size`.
 *
 * Right now this returns an empty list, so the page can't tell which boxes
 * a line touches. Once it works, the page shows which boxes the line you
 * point at would take, but it won't get that quite right until the next step.
 */
import type { Box, Line } from '../../src/games/dotsandboxes/types.ts'

export function boxesOf(line: Line, size: number): Box[] {
  // TODO: replace this line.
  return []
}
