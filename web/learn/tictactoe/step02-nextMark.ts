/**
 * Step 2: take turns
 *
 * X always begins, then O, then X again, and so on. So whenever X and O have
 * played equally often, it's X's turn. Otherwise X is one mark ahead, and
 * it's O's turn.
 *
 *     X . .
 *     . O .      two X's and one O: it's O's turn
 *     . . X
 *
 * Count the X's and the O's on the board, and return whose turn it is: 'X' or
 * 'O'. The page puts that mark on the square you click.
 *
 * Right now it's always X's turn.
 */
import type { Board, Mark } from '../../src/games/tictactoe/types.ts'

export function nextMark(board: Board): Mark {
  // TODO: replace this line.
  return 'X'
}
