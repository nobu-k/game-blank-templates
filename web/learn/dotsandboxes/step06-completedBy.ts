/**
 * Step 6: find the boxes a line completes
 *
 * A line completes a box when the box has three sides drawn already, and the
 * line is the fourth. `lines` are the lines drawn so far, and `line` is the
 * one you point at, which isn't drawn yet.
 *
 *     ·───·───·
 *     │   ║   │      The line ║ completes both boxes at the top,
 *     ·───·───·      and the line ═══ completes the box at the bottom left.
 *     │   │
 *     ·═══·   ·
 *
 * Return the boxes next to `line` (your `boxesOf`) that have three sides
 * drawn (your `sidesDrawn`).
 *
 * Right now this returns every box next to the line. So when you point at a
 * line, the page shows your mark in the boxes on both sides, as if the line
 * would take them all.
 */
import type { Box, Line } from '../../src/games/dotsandboxes/types.ts'
import { sidesDrawn } from './step04-sidesDrawn.ts'
import { boxesOf } from './step05-boxesOf.ts'

export function completedBy(
  lines: readonly Line[],
  line: Line,
  size: number,
): Box[] {
  // TODO: keep only the boxes that have three sides drawn already.
  return boxesOf(line, size)
}
