/**
 * Step 9: show the way
 *
 * The Show way button draws the way from where you are to the exit. Return
 * the squares along the shortest way from `from` to `to`, both included,
 * in order. If walls shut `to` off, return an empty list.
 *
 * Right now this returns only `from` and `to`, so the way goes in a straight
 * line, right through the walls.
 *
 * A search that tries every way one step long, then every way two steps
 * long, and so on, finds the shortest one first. It's called breadth-first
 * search. It keeps the ways still to try in a list, and takes them from the
 * front while it adds new ones at the end. A list used like that is called a
 * queue. One way to do it:
 *
 *   1. Make a grid of the squares you've seen, as in step 8, and mark
 *      `from` as seen.
 *   2. Make the queue. Each way in it is a list of squares, and at first
 *      there's only the way that has just `from`: `const queue = [[from]]`
 *   3. Go through the queue from the front:
 *      `for (let i = 0; i < queue.length; i++)`. It's fine that the queue
 *      grows while you go. For each `way` in it:
 *        - Its last square is where it got to: `way[way.length - 1]`
 *        - If that's `to`, you've found it: return `way`.
 *        - Otherwise, for each direction you can step in from there, if the
 *          square there hasn't been seen yet: mark it as seen, and put a
 *          longer way at the end of the queue: `queue.push([...way, next])`
 *   4. After the loop, nothing got to `to`: return `[]`.
 *
 * Marking squares as seen when they go in the queue keeps the search from
 * going back and forth forever. Every square goes in the queue at most once,
 * so the loop never needs more than size * size rounds, where `size` is
 * `maze.length`. To be safe, also stop there: a loop that never ends freezes
 * the page.
 */
import { DIRECTIONS } from '../../src/games/maze/types.ts'
import type { Cell, Maze } from '../../src/games/maze/types.ts'
import { neighbor } from './step01-neighbor.ts'
import { canStep } from './step04-canStep.ts'

export function shortestWay(maze: Maze, from: Cell, to: Cell): Cell[] {
  // TODO: replace this line.
  return [from, to]
}
