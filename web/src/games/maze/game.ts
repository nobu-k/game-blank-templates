/**
 * The logic of Maze as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { closedMaze } from './mazes.ts'
import { DIRECTIONS, OPPOSITE, START } from './types.ts'
import type { Cell, Direction, Maze, Visited } from './types.ts'

/** The square next to `cell` in `direction`, in the maze or not. */
export function neighbor({ col, row }: Cell, direction: Direction): Cell {
  switch (direction) {
    case 'up':
      return { col, row: row - 1 }
    case 'right':
      return { col: col + 1, row }
    case 'down':
      return { col, row: row + 1 }
    case 'left':
      return { col: col - 1, row }
  }
}

/** The direction from `from` to `to`, or undefined if `to` isn't right next to it. */
export function directionTo(from: Cell, to: Cell): Direction | undefined {
  return DIRECTIONS.find((direction) => {
    const next = neighbor(from, direction)
    return next.col === to.col && next.row === to.row
  })
}

/** Whether `cell` is a square of a maze `size` squares wide and high. */
export function isInside({ col, row }: Cell, size: number): boolean {
  return col >= 0 && row >= 0 && col < size && row < size
}

/** Whether you can step out of `cell` in `direction`: no wall is in the way. */
export function canStep(
  maze: Maze,
  { col, row }: Cell,
  direction: Direction,
): boolean {
  return !maze[row][col][direction]
}

/** Whether `cell` is the exit: the bottom-right square. */
export function isAtExit({ col, row }: Cell, size: number): boolean {
  return col === size - 1 && row === size - 1
}

/** The squares next to `cell` that are in the maze and not visited, in the order of DIRECTIONS. */
export function unvisitedNeighbors(
  cell: Cell,
  visited: Visited,
  size: number,
): Cell[] {
  return DIRECTIONS.map((direction) => neighbor(cell, direction)).filter(
    (next) => isInside(next, size) && !visited[next.row][next.col],
  )
}

/** The maze without the wall between `a` and `b`, on both sides. The same maze if they aren't neighbors. */
export function removeWall(maze: Maze, a: Cell, b: Cell): Maze {
  const direction = directionTo(a, b)
  if (!direction) return maze
  const next = maze.map((row) => [...row])
  next[a.row][a.col] = { ...next[a.row][a.col], [direction]: false }
  next[b.row][b.col] = { ...next[b.row][b.col], [OPPOSITE[direction]]: false }
  return next
}

/**
 * A new maze `size` squares wide and high, carved depth-first from the
 * start, so there is exactly one way between any two squares.
 */
export function carveMaze(
  size: number,
  random: () => number = Math.random,
): Maze {
  let maze = closedMaze(size)
  const visited = maze.map((row) => row.map(() => false))
  visited[START.row][START.col] = true
  const stack: Cell[] = [START]
  for (let i = 0; i < 2 * size * size && stack.length > 0; i++) {
    const cell = stack[stack.length - 1]
    const choices = unvisitedNeighbors(cell, visited, size)
    if (choices.length === 0) {
      stack.pop()
    } else {
      const next = choices[Math.floor(random() * choices.length)]
      maze = removeWall(maze, cell, next)
      visited[next.row][next.col] = true
      stack.push(next)
    }
  }
  return maze
}

/**
 * The shortest way from `from` to `to`: the squares along it, both ends
 * included. Empty if walls shut `to` off. It searches breadth-first: every
 * way one step long, then every way two steps long, and so on.
 */
export function shortestWay(maze: Maze, from: Cell, to: Cell): Cell[] {
  const size = maze.length
  const seen = maze.map((row) => row.map(() => false))
  seen[from.row][from.col] = true
  const queue: Cell[][] = [[from]]
  for (let i = 0; i < queue.length && i < size * size; i++) {
    const way = queue[i]
    const cell = way[way.length - 1]
    if (cell.col === to.col && cell.row === to.row) return way
    for (const direction of DIRECTIONS) {
      const next = neighbor(cell, direction)
      if (canStep(maze, cell, direction) && !seen[next.row][next.col]) {
        seen[next.row][next.col] = true
        queue.push([...way, next])
      }
    }
  }
  return []
}
