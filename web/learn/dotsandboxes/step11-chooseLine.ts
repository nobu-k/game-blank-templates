/**
 * Step 11: take what's on offer
 *
 * This picks the line the computer draws on Medium. The code below picks a
 * random safe line, or any free line when no line is safe. But when you leave
 * a box with three sides, the computer doesn't take it. Make it take boxes
 * first:
 *
 *   1. Find the free lines that complete a box: the ones for which your
 *      `completedBy` doesn't return an empty list.
 *   2. If there are any, pick one of them. If there are none, pick from the
 *      safe lines as below, and if there are none of those either, from all
 *      free lines.
 *
 * `random()` gives a number from 0 up to, but not including, 1. So
 * `Math.floor(random() * list.length)` is a random position in `list`.
 * Once every line is drawn, the lists are empty, and this returns undefined.
 */
import type { GameState, Line } from '../../src/games/dotsandboxes/types.ts'
import { allLines } from './step02-allLines.ts'
import { isDrawn } from './step03-isDrawn.ts'
import { completedBy } from './step06-completedBy.ts'
import { safeLines } from './step10-safeLines.ts'

export function chooseLine(
  state: GameState,
  random: () => number = Math.random,
): Line | undefined {
  // TODO: take a box whenever a line completes one.
  const { lines, size } = state
  const free = allLines(size).filter((line) => !isDrawn(lines, line))
  const safe = safeLines(lines, size)
  const choices = safe.length > 0 ? safe : free
  return choices[Math.floor(random() * choices.length)]
}
