/**
 * Step 8: look all the way ahead
 *
 * This is the brain of the computer on Hard, and the biggest step. Take your
 * time!
 *
 * Return how the game ends for `mark` if both players play perfectly from
 * here on: 1 if `mark` wins, 0 for a draw and -1 if `mark` loses.
 *
 * Playing perfectly means that whoever's turn it is picks their best move. And
 * to know which move is best, you need to know how the game ends after each
 * one. That's what this function finds out, so it calls itself:
 *
 *   1. If there's a winner, return 1 if it's `mark` and -1 if it isn't.
 *   2. If the board is full, return 0.
 *   3. Find out whose turn it is: `const turn = nextMark(board)`
 *   4. For each empty square, put `turn` there and call `minimax` on the new
 *      board, with the same `mark` as before. Collect the results in a list.
 *   5. If it's `mark`'s turn, they pick the move that's best for them:
 *      return the highest result. If not, the other player picks the move
 *      that's worst for `mark`: return the lowest.
 *
 * Max for you, min for the other player: that's why it's called minimax.
 * Points 1 and 2 make sure it stops. Every call has one more mark on the
 * board, and sooner or later someone wins or the board is full.
 *
 * The computer on Hard asks minimax about every free square and picks one
 * with the highest result. Right now every square gives 0, so Hard takes a
 * win when it sees one, and otherwise plays at random.
 */
import type { Board, Mark } from '../../src/games/tictactoe/types.ts'
import { placeMark } from './step01-placeMark.ts'
import { nextMark } from './step02-nextMark.ts'
import { emptySquares } from './step03-emptySquares.ts'
import { winner } from './step05-winner.ts'
import { isFull } from './step06-isFull.ts'

export function minimax(board: Board, mark: Mark): number {
  // TODO: replace this line.
  return 0
}
