/**
 * The logic of Snake as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { COLS, ROWS } from './types.ts'
import type { Cell, Direction, Snake } from './types.ts'

/** The cell next to `cell` in `direction`, on the board or not. */
export function nextCell({ col, row }: Cell, direction: Direction): Cell {
  switch (direction) {
    case 'up':
      return { col, row: row - 1 }
    case 'down':
      return { col, row: row + 1 }
    case 'left':
      return { col: col - 1, row }
    case 'right':
      return { col: col + 1, row }
  }
}

/** The snake one cell further on: a new head in front, and no tail. */
export function moveSnake(snake: Snake, direction: Direction): Snake {
  return [nextCell(snake[0], direction), ...snake.slice(0, -1)]
}

/** The way to go after asking for `requested`. The snake can't turn back. */
export function turn(current: Direction, requested: Direction): Direction {
  const opposite = { up: 'down', down: 'up', left: 'right', right: 'left' }
  return requested === opposite[current] ? current : requested
}

/** Whether `cell` is off the board, so a head there has hit a wall. */
export function hitsWall({ col, row }: Cell): boolean {
  return col < 0 || col >= COLS || row < 0 || row >= ROWS
}

/** Whether `a` and `b` are the same cell, even if they are two objects. */
export function sameCell(a: Cell, b: Cell): boolean {
  return a.col === b.col && a.row === b.row
}

/** A random cell the snake isn't on, or undefined if it fills the board. */
export function randomFreeCell(
  snake: Snake,
  random: () => number = Math.random,
): Cell | undefined {
  const free: Cell[] = []
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const cell = { col, row }
      if (!snake.some((part) => sameCell(part, cell))) free.push(cell)
    }
  }
  return free[Math.floor(random() * free.length)]
}

/** The snake after one move. On the food it keeps its tail, so it grows. */
export function moveOrGrow(
  snake: Snake,
  direction: Direction,
  food: Cell,
): Snake {
  const head = nextCell(snake[0], direction)
  return sameCell(head, food) ? [head, ...snake] : moveSnake(snake, direction)
}

/** Whether the head is on the same cell as another part of the snake. */
export function hitsItself([head, ...body]: Snake): boolean {
  return body.some((part) => sameCell(part, head))
}

/** How many cells a second a snake of `length` cells moves. */
export function speedFor(length: number): number {
  return Math.min(4 + length / 3, 12)
}
