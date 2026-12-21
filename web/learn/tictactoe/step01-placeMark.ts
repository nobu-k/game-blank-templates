/**
 * Step 1: put a mark on the board
 *
 * The board is a list of nine squares, row by row from the top left. A
 * square holds 'X', 'O', or null while it's empty. Its number is its place in
 * the list:
 *
 *      0 | 1 | 2
 *     ---+---+---        board = ['X', null, null,
 *      3 | 4 | 5                  null, 'O', null,
 *     ---+---+---                 null, null, null]
 *      6 | 7 | 8
 *
 * So board[4] is the center square, and on this board it holds an 'O'.
 *
 * Return a new board with `mark` on square number `square`. But if that square
 * already has a mark, return `board` as it is: nobody may take a square
 * that's taken. Leave `board` itself unchanged in both cases.
 *
 * Right now this returns `board` as it is, so clicking a square does nothing.
 */
import type { Board, Mark } from '../../src/games/tictactoe/types.ts'

export function placeMark(board: Board, square: number, mark: Mark): Board {
  // TODO: replace this line.
  return board
}
