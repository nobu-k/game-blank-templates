/**
 * Step 5: add up the points
 *
 * This moves the whole board to the left: every row slides, then merges.
 * Each call to mergeRow gives points too, but this throws them away, so
 * Score stays at 0.
 *
 * Add up the points of all the rows, and return them with the new board:
 *
 *     2 2 . .             4 . . .
 *     4 . 4 .    --->     8 . . .     points: 4 + 8 = 12
 *     . . . 2             2 . . .
 *     8 4 2 .             8 4 2 .
 *
 * You'll need a loop over the rows instead of `board.map`, so that you can
 * keep the points of each row as you go.
 */
import type { Board, Moved } from '../../src/games/doubles/types.ts'
import { slideRow } from './step03-slideRow.ts'
import { mergeRow } from './step04-mergeRow.ts'

export function moveLeft(board: Board): Moved {
  // TODO: add up the points.
  return {
    board: board.map((row) => mergeRow(slideRow(row)).row),
    points: 0,
  }
}
