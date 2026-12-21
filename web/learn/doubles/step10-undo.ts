/**
 * Step 10: take back a move
 *
 * `state.present` is the turn on the screen: its board and its score.
 * `state.previous` is the turn before the last move. It is null at the start
 * of a game, and right after an undo.
 *
 * Return a new state in which:
 *
 *   - `present` is `state.previous`,
 *   - `previous` is null, so you can only take back one move,
 *   - everything else is the same as in `state`.
 *
 * If `state.previous` is null, there is nothing to take back: return
 * `state` itself.
 *
 * Don't change `state`: make a new object. None of your functions has ever
 * changed a board, only made new ones. That's why the board from before the
 * move is still there to go back to.
 */
import type { GameState } from '../../src/games/doubles/types.ts'

export function undo(state: GameState): GameState {
  // TODO: replace this line.
  return state
}
