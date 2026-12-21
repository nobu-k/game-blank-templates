/**
 * Step 7: move every way
 *
 * Right now ← moves the tiles left, and → turns the board twice, moves it
 * left and turns it back. ↑ and ↓ still move left. Make every arrow work.
 *
 * Each quarter turn clockwise puts another edge of the board on the left:
 *
 *     direction   turns before moving left
 *     'left'      0
 *     'right'     2
 *     'down'      ?
 *     'up'        ?
 *
 * Work out the turns for down and up: after one turn, which edge of the board
 * is on the left? Then:
 *
 *   1. Turn the board that many times with rotate, in a loop.
 *   2. Move it left with moveLeft.
 *   3. Turn the new board back. Four turns make a whole turn, so turn it as
 *      many times as it takes to make four in all.
 *   4. Return the turned-back board and the points from moveLeft.
 */
import type { Board, Direction, Moved } from '../../src/games/doubles/types.ts'
import { moveLeft } from './step05-moveLeft.ts'
import { rotate } from './step06-rotate.ts'

export function move(board: Board, direction: Direction): Moved {
  // TODO: replace all of this.
  if (direction !== 'right') return moveLeft(board)
  const moved = moveLeft(rotate(rotate(board)))
  return { board: rotate(rotate(moved.board)), points: moved.points }
}
