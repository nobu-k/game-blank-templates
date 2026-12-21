/**
 * Step 2: move the snake
 *
 * The snake is a list of cells, head first and tail last:
 *
 *     . . . . .     [{ col: 3, row: 1 },
 *     . o o H .      { col: 2, row: 1 },
 *                    { col: 1, row: 1 }]
 *
 * To move it one cell, put a new head in front, on the next cell, and take the
 * tail away:
 *
 *     . . . . .     [{ col: 4, row: 1 },
 *     . . o o H      { col: 3, row: 1 },
 *                    { col: 2, row: 1 }]
 *
 * Right now this puts the new head in front but keeps the tail, so the snake
 * leaves a trail behind it. `[head, ...snake]` makes a new list: `head`, then
 * every cell of `snake`. Make it every cell but the last.
 *
 * Return a new list, and leave `snake` itself as it is.
 */
import type { Direction, Snake } from '../../src/games/snake/types.ts'
import { nextCell } from './step01-nextCell.ts'

export function moveSnake(snake: Snake, direction: Direction): Snake {
  // TODO: take the tail away.
  return [nextCell(snake[0], direction), ...snake]
}
