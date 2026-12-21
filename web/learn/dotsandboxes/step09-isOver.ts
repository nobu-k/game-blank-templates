/**
 * Step 9: end the game
 *
 * The game is over when every line is drawn. Return true then, and false
 * while there are lines left to draw.
 *
 * `state.lines` holds the lines drawn so far, and `state.size` is the
 * number of boxes in a row. You have a function that lists every line of a
 * board that size.
 *
 * Right now this always says false. So when the last line is drawn, nobody
 * wins: the game waits for a line that can't be drawn.
 */
import type { GameState } from '../../src/games/dotsandboxes/types.ts'
import { allLines } from './step02-allLines.ts'

export function isOver(state: GameState): boolean {
  // TODO: replace this line.
  return false
}
