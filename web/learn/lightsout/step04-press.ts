/**
 * Step 4: press a light
 *
 * Pressing a light switches it and its neighbors:
 *
 *     . . .                                 . # .
 *     . . .   press(board, { col: 1,        # # #
 *     . . .          row: 1 })      --->    . # .
 *
 * Right now a press switches only the light itself. Return the board after
 * the whole press: flip the light at `cell`, then flip each of its neighbors,
 * one after the other. Each flip starts from the board the one before made:
 *
 *     let next = flip(board, cell)
 *     next = flip(next, …)
 *
 * `neighborsOf` gives you the neighbors, and `for (const neighbor of list)`
 * goes through a list one by one.
 */
import type { Board, Cell } from '../../src/games/lightsout/types.ts'
import { flip } from './step02-flip.ts'
import { neighborsOf } from './step03-neighborsOf.ts'

export function press(board: Board, cell: Cell): Board {
  // TODO: flip the neighbors too.
  return flip(board, cell)
}
