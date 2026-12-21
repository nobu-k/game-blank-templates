/**
 * Step 8: jumping is a must
 *
 * In checkers you can't skip a jump. If any of your pieces can jump, you
 * have to jump, with one of them. Only when none can jump may you make a
 * simple move.
 *
 * The loops below go over every square, and collect the simple moves and
 * the jumps of all of `player`'s pieces in one list. Change them so that the
 * function returns only the jumps when there are any, and the simple moves
 * when there are none.
 *
 * The page asks this function which moves are allowed: it rings the pieces
 * that can move, and the computer picks its moves from this list. Right now
 * you may skip a jump, and so may the computer.
 */
import { SIZE } from '../../src/games/checkers/types.ts'
import type { Board, Move, Player } from '../../src/games/checkers/types.ts'
import { pieceAt } from './step03-pieceAt.ts'
import { simpleMoves } from './step05-simpleMoves.ts'
import { jumpsFrom } from './step06-jumpsFrom.ts'

export function legalMoves(board: Board, player: Player): Move[] {
  // TODO: return only the jumps when there are any.
  const moves: Move[] = []
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      const cell = { col, row }
      if (pieceAt(board, cell)?.player === player) {
        moves.push(...simpleMoves(board, cell))
        moves.push(...jumpsFrom(board, cell))
      }
    }
  }
  return moves
}
