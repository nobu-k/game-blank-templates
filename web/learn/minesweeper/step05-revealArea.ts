/**
 * Step 5: open whole areas at once
 *
 * A square with no mines around it shows no number, and all its neighbors are
 * safe. So the game reveals them for you. If one of them has no mines around
 * it either, its neighbors open too, and so on:
 *
 *     . . . . .                     0 0 0 0 0
 *     . . . . .                     0 0 1 1 1
 *     . . . * .        --->         0 0 1 * .
 *     . . . . .                     1 1 1 . .
 *     * . . . .                     * . . . .
 *
 *               revealArea(board, { col: 0, row: 0 })
 *
 * (`.` is a covered square, `*` a covered mine, and a digit a revealed square
 * with its number. The game shows 0 as an empty square.)
 *
 * This is the biggest step. Take your time! One way to do it:
 *
 *   1. Look up the square at `cell`. If it's revealed already or has a flag,
 *      return `board` as it is.
 *   2. Reveal it with your `reveal` from step 1. Keep the new board in a
 *      variable: `let next = …`
 *   3. If the square has a mine, or `countMinesAround` isn't 0, return `next`.
 *   4. Otherwise, for each neighbor: `next = revealArea(next, neighbor)`
 *   5. Return `next`.
 *
 * A function that calls itself is called recursive. What would happen without
 * the first part of 1?
 *
 * Right now this reveals only the one square.
 */
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'
import { reveal } from './step01-reveal.ts'
import { neighborsOf } from './step02-neighborsOf.ts'
import { countMinesAround } from './step04-countMinesAround.ts'

export function revealArea(board: Board, cell: Cell): Board {
  // TODO: replace this line.
  return reveal(board, cell)
}
