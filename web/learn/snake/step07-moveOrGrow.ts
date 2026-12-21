/**
 * Step 7: grow
 *
 * Each time the snake eats, it grows one cell longer. The trick: on the move
 * that reaches the food, the snake keeps its tail.
 *
 *     . . * .              . . H .
 *     o o H .   'up' --->  o o o .
 *
 * Find the cell the head moves to. If the food is there, return the whole
 * snake with that cell in front. If not, move the snake as usual, with your
 * `moveSnake`.
 *
 * Right now the snake always moves as usual, so it never grows. Return a new
 * list, and leave `snake` itself as it is.
 */
import type { Cell, Direction, Snake } from '../../src/games/snake/types.ts'
import { nextCell } from './step01-nextCell.ts'
import { moveSnake } from './step02-moveSnake.ts'
import { sameCell } from './step05-sameCell.ts'

export function moveOrGrow(
  snake: Snake,
  direction: Direction,
  food: Cell,
): Snake {
  // TODO: keep the tail when the head reaches the food.
  return moveSnake(snake, direction)
}
