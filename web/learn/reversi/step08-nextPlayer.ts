/**
 * Step 8: pass, or end the game
 *
 * After `player` has moved, it's usually the other player's turn. But a
 * player without a move has to pass, and when neither player can move, the
 * game is over. Return whose turn it is next:
 *
 *   1. the other player, if they have a move;
 *   2. else `player` again, if they have a move: the other one passes;
 *   3. else null: the game is over.
 *
 * `legalMoves` tells you who has a move.
 *
 * Right now it's always the other player's turn. So when someone has no
 * move, the game gets stuck, and it never ends.
 */
import type { Board, Player } from '../../src/games/reversi/types.ts'
import { legalMoves } from './step06-legalMoves.ts'

export function nextPlayer(board: Board, player: Player): Player | null {
  // TODO: let players pass, and end the game.
  return player === 'yellow' ? 'purple' : 'yellow'
}
