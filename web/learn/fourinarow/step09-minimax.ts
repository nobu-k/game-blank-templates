/**
 * Step 9: look further ahead
 *
 * This is the brain of the computer on Hard, and the biggest step. Take your
 * time!
 *
 * Return how the game goes for `disc` if both players play their best for
 * the next `depth` discs: 1 if `disc` surely wins by then, -1 if it surely
 * loses, and 0 if nobody has won by then, or the board is full.
 *
 * Playing your best means picking the move that turns out best for you. To
 * know which one that is, you need to know how the game goes after each move.
 * That's what this function finds out, so it calls itself:
 *
 *   1. If there's a winner, return 1 if it's `disc` and -1 if it isn't.
 *   2. If `depth` is 0 or the board is full, stop looking: return 0.
 *   3. Find out whose turn it is: `const turn = nextDisc(board)`
 *   4. For each column with room, drop `turn` there and call `minimax` on
 *      the new board, with the same `disc` as before and `depth - 1`.
 *      Collect the results in a list.
 *   5. If it's `disc`'s turn, they pick the move that's best for them:
 *      return the highest result. If not, the other player picks the move
 *      that's worst for `disc`: return the lowest.
 *
 * Max for you, min for the other player: that's why it's called minimax.
 * Point 2 makes sure it stops. A game of Four in a Row can go trillions of
 * ways, far too many to try them all, so each call looks one disc less far.
 *
 * The computer on Hard asks minimax about every column, 5 discs deep, and
 * picks the best one nearest the middle. Right now every column gives 0, so
 * Hard takes a win when it sees one, and otherwise drops into the middle.
 */
import type { Board, Disc } from '../../src/games/fourinarow/types.ts'
import { dropDisc } from './step02-dropDisc.ts'
import { nextDisc } from './step03-nextDisc.ts'
import { validColumns } from './step04-validColumns.ts'
import { winner } from './step06-winner.ts'
import { isFull } from './step07-isFull.ts'

export function minimax(board: Board, disc: Disc, depth: number): number {
  // TODO: replace this line.
  return 0
}
