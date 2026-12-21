/**
 * Step 6: put the food somewhere new
 *
 * This picks where food appears: at the start, and each time the snake eats.
 * Right now that's always the same cell. Return a random cell instead, but
 * never one the snake is on.
 *
 * One way to do it:
 *
 *   1. Make an empty list: `const free: Cell[] = []`
 *   2. Loop over the rows, from 0 up to ROWS - 1. Inside that loop, loop over
 *      the columns, from 0 up to COLS - 1. That visits every cell, row by
 *      row, the way you read a page.
 *   3. For each `{ col, row }`, find out with `sameCell` whether a part of
 *      the snake is on it. If none is, push the cell onto `free`.
 *   4. Return a random cell from the list:
 *      `free[Math.floor(random() * free.length)]`
 *
 * Go row by row: the checks pass in a `random` that always gives the same
 * number, so they expect one particular cell.
 *
 * If the snake ever fills the whole board, `free` is empty, and picking from
 * it gives `undefined`. That's right: there's no room left, and you win.
 */
import { COLS, ROWS } from '../../src/games/snake/types.ts'
import type { Cell, Snake } from '../../src/games/snake/types.ts'
import { sameCell } from './step05-sameCell.ts'

export function randomFreeCell(
  snake: Snake,
  random: () => number = Math.random,
): Cell | undefined {
  // TODO: replace this line.
  return { col: 14, row: 7 }
}
