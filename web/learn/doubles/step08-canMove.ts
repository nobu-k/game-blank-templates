/**
 * Step 8: notice the end of the game
 *
 * The game is over when no arrow can change the board. Return true while
 * some move still would, and false when none would.
 *
 * Think about it before you write code:
 *
 *   - When there is an empty square, some tile can always slide into it.
 *   - When the board is full, nothing can slide. Only a merge can change it,
 *     and every merge scores points.
 *
 * So:
 *
 *   1. If emptyCells finds any square, return true.
 *   2. If moveLeft(board) scores points, two tiles in a row can merge: true.
 *   3. Turn the board with rotate, and the columns become rows. If moveLeft
 *      scores points on that, two tiles in a column can merge: true.
 *   4. Otherwise, return false.
 *
 * Right now this always says true, so a full board that is stuck just sits
 * there.
 */
import type { Board } from '../../src/games/doubles/types.ts'
import { emptyCells } from './step01-emptyCells.ts'
import { moveLeft } from './step05-moveLeft.ts'
import { rotate } from './step06-rotate.ts'

export function canMove(board: Board): boolean {
  // TODO: replace this line.
  return true
}
