/**
 * Step 9: grab the most discs
 *
 * The computer on Medium is greedy: it plays the move that flips the most
 * discs. Return that move for `player`, or null if they have no move. If
 * several moves flip just as many, return the first of them in the list
 * from `legalMoves`.
 *
 * One way to do it: go through the moves and remember the best one so far
 * and how many discs it flips. Whenever a move flips more than that, it's
 * the new best.
 *
 * Right now this returns the first move in the list, the one nearest the
 * top, whatever it flips.
 */
import type { Board, Cell, Player } from '../../src/games/reversi/types.ts'
import { flipsFor } from './step05-flipsFor.ts'
import { legalMoves } from './step06-legalMoves.ts'

export function mostFlips(board: Board, player: Player): Cell | null {
  // TODO: replace this line.
  return legalMoves(board, player)[0] ?? null
}
