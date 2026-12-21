/**
 * Step 4: walls stop you
 *
 * Each square of the maze knows which of its four sides have a wall. The
 * square in column `col` of row `row` is `maze[row][col]` (the row
 * first!), an object such as
 *
 *     { up: true, right: false, down: true, left: true }
 *
 * where true means a wall. This square is open only to the right:
 *
 *     +---+
 *     |
 *     +---+
 *
 * Return true if you can step out of `cell` in `direction`, because there's
 * no wall on that side of it, and false if there is one.
 *
 * The edge of the maze has walls all around, so you don't need `isInside`
 * here.
 *
 * Right now this always says yes, so you walk straight through walls.
 */
import type { Cell, Direction, Maze } from '../../src/games/maze/types.ts'

export function canStep(maze: Maze, cell: Cell, direction: Direction): boolean {
  // TODO: replace this line.
  return true
}
