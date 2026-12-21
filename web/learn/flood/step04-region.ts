/**
 * Step 4: flood the region
 *
 * This is the heart of the game, and the biggest step. Take your time!
 *
 * Your region is the top-left square, together with every square you can
 * reach from it by stepping to a neighbor of the same color, again and again:
 *
 *     0 0 1 2          # # . .
 *     1 0 0 2          . # # .
 *     1 1 0 2   --->   . . # .        (# is in the region)
 *     2 0 0 0          . # # #
 *
 * Right now this returns the corner and its neighbors of the same color, but
 * not their neighbors, and so on. So the region never gets further than one
 * step from the corner.
 *
 * Return a list of every cell in the region, each of them once. One way:
 *
 *   1. Remember the corner's color: `const color = colorAt(board, CORNER)`
 *   2. Make an empty list for the region: `const cells: Cell[] = []`
 *   3. Inside this function, write another one, `visit(cell)`:
 *        - If the square at `cell` has another color, stop: `return`.
 *        - If `cells` has this cell already, stop too.
 *        - Put the cell in `cells`.
 *        - Call `visit` for each of the cell's neighbors.
 *   4. Call `visit(CORNER)`, then return `cells`.
 *
 * A function that calls itself is called recursive. What would happen if it
 * didn't check whether `cells` has the cell already?
 */
import { CORNER } from '../../src/games/flood/types.ts'
import type { Board, Cell } from '../../src/games/flood/types.ts'
import { colorAt } from './step01-colorAt.ts'
import { neighborsOf } from './step02-neighborsOf.ts'

export function region(board: Board): Cell[] {
  // TODO: replace all of this.
  const color = colorAt(board, CORNER)
  const sameColor = neighborsOf(CORNER, board.length).filter(
    (cell) => colorAt(board, cell) === color,
  )
  return [CORNER, ...sameColor]
}
