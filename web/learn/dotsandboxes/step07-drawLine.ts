/**
 * Step 7: take the boxes
 *
 * The page calls this when the player whose turn it is, `state.turn`, draws
 * `line`. Return the game after that line, with
 *
 *   - `lines`: the old lines and `line`. The code below does that already.
 *   - `owners`: every box that the line completes belongs to the player now.
 *   - `turn`: the same player if the line completed a box, because they draw
 *     again. Otherwise the other player.
 *
 * `state.owners` is a list of rows, and each row a list of owners:
 * `state.owners[row][col]` is 'blue', 'red', or null if nobody has that box.
 *
 *   1. Find the boxes that the line completes with your `completedBy`.
 *   2. Copy the owners. Copying the outer list isn't enough, because the copy
 *      would hold the same rows. Copy each row too:
 *      `const owners = state.owners.map((row) => [...row])`
 *   3. In the copy, give each completed box to the player:
 *      `owners[box.row][box.col] = state.turn`
 *   4. Work out whose turn it is next.
 *   5. Return the new game. `{ ...state, lines: … }` makes a copy of
 *      `state` with other lines: add `owners` and `turn` in the same way.
 *
 * Leave `state` itself as it is: the page still needs it.
 *
 * Right now the line is drawn, but nobody gets any boxes, and the turn always
 * goes to the other player.
 */
import type { GameState, Line } from '../../src/games/dotsandboxes/types.ts'
import { completedBy } from './step06-completedBy.ts'

export function drawLine(state: GameState, line: Line): GameState {
  // TODO: give the player the boxes the line completes, and another turn.
  const other = state.turn === 'blue' ? 'red' : 'blue'
  return { ...state, lines: [...state.lines, line], turn: other }
}
