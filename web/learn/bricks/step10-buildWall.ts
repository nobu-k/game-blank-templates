/**
 * Step 10: build the whole wall
 *
 * The game calls this at the start of each level, for the bricks to break.
 * Right now it builds only the top row: the loop goes along the columns and
 * puts a brick in each, BRICK_WIDTH + BRICK_GAP further right every time.
 *
 * Build all BRICK_ROWS rows. Put the loop inside another loop that counts the
 * rows, from 0 up to BRICK_ROWS - 1. Each row is BRICK_HEIGHT + BRICK_GAP
 * further down than the one above it, and its bricks get its `row` number:
 *
 *     row 0   [] [] [] [] [] [] [] [] [] []    y: 40
 *     row 1   [] [] [] [] [] [] [] [] [] []    y: 62
 *     row 2   [] [] [] [] [] [] [] [] [] []    y: 84
 *     row 3   [] [] [] [] [] [] [] [] [] []    y: 106
 *     row 4   [] [] [] [] [] [] [] [] [] []    y: 128
 *
 * Go row by row from the top, and each row from left to right, the way you
 * read a page: the checks expect the bricks in that order.
 */
import {
  BRICK_COLS,
  BRICK_GAP,
  BRICK_HEIGHT,
  BRICK_ROWS,
  BRICK_WIDTH,
  WALL_LEFT,
  WALL_TOP,
} from '../../src/games/bricks/types.ts'
import type { Brick } from '../../src/games/bricks/types.ts'

export function buildWall(): Brick[] {
  const bricks: Brick[] = []
  // TODO: build every row, not only the top one.
  for (let col = 0; col < BRICK_COLS; col++) {
    bricks.push({
      row: 0,
      x: WALL_LEFT + col * (BRICK_WIDTH + BRICK_GAP),
      y: WALL_TOP,
      width: BRICK_WIDTH,
      height: BRICK_HEIGHT,
    })
  }
  return bricks
}
