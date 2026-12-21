/**
 * Mazes that don't come from the steps: one with every wall up, the winding
 * one that learning mode starts out with, and the walk that shows a maze
 * being carved. Nothing here imports game.ts, so step files and checks in
 * learning mode can use it too.
 */
import { DIRECTIONS, START } from './types.ts'
import type { Cell, Maze } from './types.ts'

const STEPS = {
  up: { col: 0, row: -1 },
  right: { col: 1, row: 0 },
  down: { col: 0, row: 1 },
  left: { col: -1, row: 0 },
}

/** A maze `size` squares wide and high in which every square is closed in. */
export function closedMaze(size: number): Maze {
  return Array.from({ length: size }, () =>
    Array.from({ length: size }, () => ({
      up: true,
      right: true,
      down: true,
      left: true,
    })),
  )
}

/**
 * One corridor that winds from the start to the bottom: right along the top
 * row, down at its end, left along the next row, down again, and so on.
 */
export function windingMaze(size: number): Maze {
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) => {
      // Even rows run to the right and turn down at their right end.
      const end = row % 2 === 0 ? size - 1 : 0
      const start = row % 2 === 0 ? 0 : size - 1
      return {
        up: row === 0 || col !== start,
        right: col === size - 1,
        down: row === size - 1 || col !== end,
        left: col === 0,
      }
    }),
  )
}

/**
 * The squares a digger would go to, one by one, to carve `maze` depth-first
 * from the start: on through an opening to a square it hasn't been to, picked
 * at random, and back one square where there is none. It ends at the last
 * new square, without the way back from there. Only squares the start leads
 * to are in it.
 */
export function carveWalk(maze: Maze, random: () => number): Cell[] {
  const isOpen = ({ col, row }: Cell) => maze[row]?.[col] !== undefined
  if (!isOpen(START)) return []
  const seen = maze.map((squares) => squares.map(() => false))
  seen[START.row][START.col] = true
  const stack: Cell[] = [START]
  const walk: Cell[] = [START]
  let lastNew = 0
  while (stack.length > 0) {
    const cell = stack[stack.length - 1]
    const walls = maze[cell.row][cell.col]
    const ways = DIRECTIONS.filter((direction) => !walls[direction])
      .map((direction) => ({
        col: cell.col + STEPS[direction].col,
        row: cell.row + STEPS[direction].row,
      }))
      .filter((next) => isOpen(next) && !seen[next.row][next.col])
    if (ways.length === 0) {
      stack.pop()
      if (stack.length > 0) walk.push(stack[stack.length - 1])
    } else {
      lastNew = walk.length
      const next = ways[Math.floor(random() * ways.length)]
      seen[next.row][next.col] = true
      stack.push(next)
      walk.push(next)
    }
  }
  return walk.slice(0, lastNew + 1)
}
