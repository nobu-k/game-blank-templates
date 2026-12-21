/**
 * Mazes as text, for the checks in learn/ and the tests. `mazeFrom` reads a
 * drawing such as this one, and `drawMaze` makes one:
 *
 *     +---+---+
 *     |       |
 *     +   +---+
 *     |       |
 *     +---+---+
 *
 * A wall that only one of its two squares has is drawn as ?.
 */
import type { Cell, Maze, Visited } from './types.ts'

export function mazeFrom(drawing: string): Maze {
  const lines = drawing
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
  const rows = (lines.length - 1) / 2
  const cols = (lines[0].length - 1) / 4
  return Array.from({ length: rows }, (_, row) =>
    Array.from({ length: cols }, (_, col) => {
      const middle = lines[row * 2 + 1]
      return {
        up: lines[row * 2][col * 4 + 2] === '-',
        right: middle[col * 4 + 4] === '|',
        down: lines[row * 2 + 2][col * 4 + 2] === '-',
        left: middle[col * 4] === '|',
      }
    }),
  )
}

/** Whether a wall shows between two squares: both have it, neither, or only one. */
function wall(
  a: boolean | undefined,
  b: boolean | undefined,
  [both, none, one]: readonly string[],
): string {
  if (a === undefined || b === undefined) return (a ?? b) ? both : none
  if (a && b) return both
  return a || b ? one : none
}

/** A mark of one or two characters, centered in the three of a square. */
const inSquare = (mark: string) => mark.padStart(2).padEnd(3).slice(0, 3)

/** The maze as text, with `mark(cell)` in each square. */
export function drawMaze(
  maze: Maze,
  mark: (cell: Cell) => string = () => '',
): string {
  const cols = Math.max(0, ...maze.map((squares) => squares.length))
  const lines: string[] = []
  for (let row = 0; row <= maze.length; row++) {
    let between = '+'
    for (let col = 0; col < cols; col++) {
      between += wall(maze[row - 1]?.[col]?.down, maze[row]?.[col]?.up, [
        '---',
        '   ',
        ' ? ',
      ])
      between += '+'
    }
    lines.push(between)
    if (row === maze.length) break
    let squares = ''
    for (let col = 0; col <= cols; col++) {
      squares += wall(maze[row][col - 1]?.right, maze[row][col]?.left, [
        '|',
        ' ',
        '?',
      ])
      if (col < cols) squares += inSquare(mark({ col, row }))
    }
    lines.push(squares)
  }
  return lines.join('\n')
}

/** A `visited` grid from rows of x (visited) and . (not). */
export function visitedFrom(drawing: string): Visited {
  return drawing
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map((line) => line.split(/\s+/).map((mark) => mark === 'x'))
}

/** A `visited` grid as rows of x and ., with `mark(cell)` where it gives one. */
export function drawVisited(
  visited: Visited,
  mark: (cell: Cell) => string | undefined = () => undefined,
): string {
  return visited
    .map((squares, row) =>
      squares
        .map((isVisited, col) => mark({ col, row }) ?? (isVisited ? 'x' : '.'))
        .join(' '),
    )
    .join('\n')
}
