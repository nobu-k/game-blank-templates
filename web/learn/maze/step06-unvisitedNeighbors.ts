/**
 * Step 6: where haven't you been?
 *
 * The faint trail shows the squares you've been to. The game keeps it as a
 * grid of true and false, one for each square: `visited[row][col]` is true
 * if you've been there.
 *
 *     visited                       the squares around (1, 1)
 *     [true,  true,  false],        up     (1, 0)   visited
 *     [false, true,  false],        right  (2, 1)
 *     [false, false, false],        down   (1, 2)
 *                                   left   (0, 1)
 *
 * Return a list of the squares next to `cell` that are in the maze and not
 * visited. Here that's (2, 1), (1, 2) and (0, 1). Walls don't matter.
 *
 * List them in the order of `DIRECTIONS`: up, right, down, left. In step 8
 * you'll pick one from this list at random, and the checks there count on
 * that order.
 *
 * Careful at the edges: `visited[-1]` doesn't exist, and reading a column
 * from it crashes. So check `isInside` first.
 *
 * Right now this returns an empty list. Once it works, little arrows next to
 * you point the ways to squares you haven't been to yet.
 */
import { DIRECTIONS } from '../../src/games/maze/types.ts'
import type { Cell, Visited } from '../../src/games/maze/types.ts'
import { neighbor } from './step01-neighbor.ts'
import { isInside } from './step03-isInside.ts'

export function unvisitedNeighbors(
  cell: Cell,
  visited: Visited,
  size: number,
): Cell[] {
  // TODO: replace this line.
  return []
}
