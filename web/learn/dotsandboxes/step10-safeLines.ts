/**
 * Step 10: play it safe
 *
 * The computer on Medium tries not to give boxes away. Drawing the third
 * side of a box gives it away: the other player draws the fourth and takes
 * it.
 *
 * Return the lines that are safe to draw. Those are the lines that
 *
 *   - are not drawn yet, and
 *   - have fewer than 2 sides drawn in each of their boxes, so they don't
 *     make a third side.
 *
 *     ·───·   ·
 *     │              The top left box has 2 sides, so its other 2 sides
 *     ·   ·   ·      aren't safe. The other 7 free lines are.
 *
 *     ·   ·───·
 *
 * Right now this returns an empty list, so the computer on Medium finds no
 * safe line and draws any line at all.
 */
import type { Line } from '../../src/games/dotsandboxes/types.ts'
import { allLines } from './step02-allLines.ts'
import { isDrawn } from './step03-isDrawn.ts'
import { sidesDrawn } from './step04-sidesDrawn.ts'
import { boxesOf } from './step05-boxesOf.ts'

export function safeLines(lines: readonly Line[], size: number): Line[] {
  // TODO: replace this line.
  return []
}
