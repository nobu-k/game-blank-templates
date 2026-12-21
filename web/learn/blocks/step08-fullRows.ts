/**
 * Step 8: find full rows
 *
 * A row is full when none of its squares is empty. Return the numbers of the
 * full rows, from the top down. For this well, that's [17, 19]:
 *
 *     row 16   . . . . . . . . . .
 *     row 17   L L L I I I I T T T
 *     row 18   L Z Z . O O J J J T
 *     row 19   S S T T T O O J Z Z
 *
 * Right now this returns an empty list, so the game never notices a full row.
 * Once it works, full rows flash and the Lines counter goes up. Making them
 * go away is the next step.
 */
import type { Well } from '../../src/games/blocks/types.ts'

export function fullRows(well: Well): number[] {
  // TODO: find the rows with no empty square.
  return []
}
