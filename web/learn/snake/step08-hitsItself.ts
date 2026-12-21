/**
 * Step 8: don't bite yourself
 *
 * Return `true` if the head, `snake[0]`, is on the same cell as any other
 * part of the snake. That happens when the head moves onto its own body, and
 * it ends the game.
 *
 * Don't compare the head with itself: it's always on its own cell!
 *
 * Right now the snake slides right through itself.
 */
import type { Snake } from '../../src/games/snake/types.ts'
import { sameCell } from './step05-sameCell.ts'

export function hitsItself(snake: Snake): boolean {
  // TODO: replace this line.
  return false
}
