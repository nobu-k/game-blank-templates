/**
 * Step 7: look one move ahead
 *
 * Return a square where `mark` would get three in a row right away, or -1 if
 * there is none:
 *
 *     X X .        winningMove(board, 'X') is 2
 *     O O .        winningMove(board, 'O') is 5
 *     . . .
 *
 * Try each empty square: put `mark` there and ask `winner` about the new
 * board. You wrote all the functions you need already.
 *
 * The computer on Medium asks this twice: first where O can win, and then
 * where X can win, so that it can block you there. Right now it never finds
 * a square, so Medium plays at random.
 */
import type { Board, Mark } from '../../src/games/tictactoe/types.ts'
import { placeMark } from './step01-placeMark.ts'
import { emptySquares } from './step03-emptySquares.ts'
import { winner } from './step05-winner.ts'

export function winningMove(board: Board, mark: Mark): number {
  // TODO: replace this line.
  return -1
}
