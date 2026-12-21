/**
 * Step 13: undo a move
 *
 * `state.present` is the turn on the screen: its board and its score.
 * `state.past` is the list of all earlier turns, oldest first.
 *
 * Return a new state in which:
 *
 *   - `present` is the last turn in `past`,
 *   - `past` no longer has that turn,
 *   - everything else is the same.
 *
 * If `past` is empty there is nothing to undo: return `state` itself.
 *
 * Don't change `state` or `state.past`: make a new object and a new list. None
 * of your functions has ever changed a board, only made new ones. That's why
 * the old boards are still around to go back to, and undo is this short.
 */
import type { GameState } from '../../src/games/samegame/types.ts'

export function undo(state: GameState): GameState {
  // TODO: replace this line.
  return state
}
