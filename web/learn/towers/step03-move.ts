/**
 * Step 3: move a disc
 *
 * Return new pegs, on which the top disc of peg `from` has moved on top of
 * peg `to`. For instance, `move(pegs, 0, 1)` does this:
 *
 *      222       |        |                    |        |        |
 *     33333      |        1         --->     33333     222       1
 *
 *     [[3, 2], [], [1]]             --->     [[3], [2], [1]]
 *
 * Don't worry yet about whether the move is allowed: that's the next step.
 *
 * Don't change `pegs` or the lists in it: make new lists. The game keeps
 * hold of the old pegs, and changing them behind its back confuses it.
 *
 * Right now this returns the pegs as they are, so a disc you drop on
 * another peg falls back on its own.
 */
import type { Pegs } from '../../src/games/towers/types.ts'
import { topDisc } from './step02-topDisc.ts'

export function move(pegs: Pegs, from: number, to: number): Pegs {
  // TODO: replace this line.
  return pegs
}
