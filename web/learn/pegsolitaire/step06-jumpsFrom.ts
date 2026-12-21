/**
 * Step 6: where can this peg go?
 *
 * Return the holes the peg at `cell` can jump to. A peg only ever lands two
 * holes away, so there are four places to look at, marked x here:
 *
 *              x
 *              o
 *          x o P o x
 *              o
 *              x
 *
 * Make a list of those four cells, then keep the ones `canJump` allows.
 *
 * Right now this returns an empty list, so when you pick a peg, no hole
 * lights up.
 */
import type { Board, Cell } from '../../src/games/pegsolitaire/types.ts'
import { canJump } from './step04-canJump.ts'

export function jumpsFrom(board: Board, cell: Cell): Cell[] {
  // TODO: replace this line.
  return []
}
