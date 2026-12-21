/**
 * Step 1: find the line under the pointer
 *
 * The board is a grid of dots. The page measures where the pointer is in
 * boxes, starting from the top left dot: `x` goes to the right and `y` goes
 * down. Here is the top of a board:
 *
 *        x = 0     1     2     3
 *    y = 0   ·     ·     ·     ·
 *
 *        1   ·     ·     ·     ·
 *                     *               * is { x: 1.5, y: 1.3 }
 *        2   ·     ·     ·     ·
 *
 * A line is an object such as `{ dir: 'across', col: 1, row: 2 }`. It starts
 * at the dot in column `col` and row `row`, and goes 'across' to the dot on
 * its right, or 'down' to the dot below it.
 *
 * Return the line closest to `point`. Only two lines can be the closest:
 *
 *   1. The closest line across is in the row of dots nearest to y, so its
 *      row is `Math.round(y)`. It starts at the dot to the left of the
 *      point, so its col is `Math.floor(x)`.
 *   2. The closest line down is in the column of dots nearest to x: its col
 *      is `Math.round(x)` and its row `Math.floor(y)`.
 *   3. The point is `Math.abs(y - row)` away from the line across, where
 *      `row` is that line's row. And it's `Math.abs(x - col)` away from the
 *      line down, where `col` is that line's col.
 *   4. Return the closer line. If both are equally close, the line across.
 *
 * For the point * above, the line across is
 * `{ dir: 'across', col: 1, row: 1 }`, 0.3 away. The line down is
 * `{ dir: 'down', col: 2, row: 1 }`, 0.5 away. So the answer is the line
 * across.
 *
 * Right now this always returns the top left line, wherever you point.
 */
import type { Line, Point } from '../../src/games/dotsandboxes/types.ts'

export function nearestLine({ x, y }: Point): Line {
  // TODO: replace this line.
  return { dir: 'across', col: 0, row: 0 }
}
