/**
 * Step 11: think one move ahead
 *
 * This is the brain of the computer on Medium, and the biggest step. Take
 * your time!
 *
 * Right now Medium plays like Easy: it picks any legal move at random, and
 * so it walks into your jumps. Make it look one move ahead instead. For each
 * of its moves, it imagines your best answer, and counts the pieces after
 * it. Then it plays the move where that count is best for it.
 *
 *   1. Work out `other`, the other player.
 *   2. Make an empty list `best` for the best moves so far, and a variable
 *      `bestScore` that starts at -Infinity, lower than any number.
 *   3. For each `move` in `legalMoves(board, player)`:
 *        a. `after` is the board after the move: `applyMove(board, move)`.
 *        b. The score of the move starts at Infinity, higher than any
 *           number. For each `reply` in `legalMoves(after, other)`, count
 *           the pieces on `applyMove(after, reply)`: `player`'s pieces
 *           minus `other`'s. If that's lower than the score, it's the new
 *           score. (If `other` has no reply at all, the score stays at
 *           Infinity: that move wins!)
 *        c. If the score is higher than `bestScore`, start `best` afresh
 *           with only this move. If it's equal, add the move to `best`.
 *           Either way, `bestScore` becomes the score.
 *   4. Return a random move from `best`, as the code below does from
 *      `moves`, or null if `best` is empty.
 *
 * In the checks, + is where the move starts, * where it ends and x the
 * piece it captures.
 */
import type { Board, Move, Player } from '../../src/games/checkers/types.ts'
import { applyMove } from './step07-applyMove.ts'
import { legalMoves } from './step08-legalMoves.ts'
import { countPieces } from './step10-countPieces.ts'

export function chooseMove(
  board: Board,
  player: Player,
  random: () => number = Math.random,
): Move | null {
  // TODO: choose from the best moves only.
  const moves = legalMoves(board, player)
  if (moves.length === 0) return null
  return moves[Math.floor(random() * moves.length)]
}
