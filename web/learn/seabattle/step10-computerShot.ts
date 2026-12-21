/**
 * Step 10: let the computer aim at random
 *
 * Right now the computer fires at the first square that isn't in `shots`,
 * row by row from the top left, starting with A1. Easy to see coming!
 *
 * Make it pick a random square instead, out of all the squares that aren't
 * in `shots`. If every square is in `shots`, return undefined.
 *
 * One way: loop over the grid as the code below does, but push every free
 * square onto a list instead of returning the first one. Then return a random
 * square from that list.
 *
 * On Hard, the computer only aims at every other square, like the dark
 * squares of a chessboard: even the shortest ship covers one of those. It
 * does that by adding the other squares to `shots` before it asks this
 * function.
 */
import { SIZE } from '../../src/games/seabattle/types.ts'
import type { Cell } from '../../src/games/seabattle/types.ts'
import { hasCell } from './step05-hasCell.ts'

export function computerShot(
  shots: readonly Cell[],
  random: () => number = Math.random,
): Cell | undefined {
  // TODO: replace all of this.
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      if (!hasCell(shots, { col, row })) return { col, row }
    }
  }
  return undefined
}
