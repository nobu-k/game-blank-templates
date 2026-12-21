import { describe, expect, it } from 'vitest'
import { drawMaze, drawVisited, mazeFrom, visitedFrom } from './drawings.ts'
import { carveMaze } from './game.ts'
import { seededRandom } from './gameState.ts'
import { carveWalk, closedMaze, windingMaze } from './mazes.ts'
import { START } from './types.ts'
import type { Cell, Maze } from './types.ts'

const key = ({ col, row }: Cell) => `${col},${row}`

/** How many openings there are between squares. */
function countOpenings(maze: Maze): number {
  return maze.flatMap((squares, row) =>
    squares.flatMap((walls, col) => [
      col + 1 < squares.length && !walls.right,
      row + 1 < maze.length && !walls.down,
    ]),
  ).filter(Boolean).length
}

describe('drawings', () => {
  it('reads a maze back the way it draws it', () => {
    const drawing = [
      '+---+---+',
      '|       |',
      '+   +---+',
      '|   |   |',
      '+---+---+',
    ].join('\n')
    const maze = mazeFrom(drawing)
    expect(maze[0][0]).toEqual({
      up: true,
      right: false,
      down: false,
      left: true,
    })
    expect(drawMaze(maze)).toBe(drawing)
  })

  it('marks a wall that only one square has', () => {
    const maze = mazeFrom('+---+---+\n|   |   |\n+---+---+')
    const oneSided = [[{ ...maze[0][0], right: false }, maze[0][1]]]
    expect(drawMaze(oneSided).split('\n')[1]).toBe('|   ?   |')
  })

  it('reads and draws visited grids', () => {
    const visited = visitedFrom('x .\n. x')
    expect(visited).toEqual([
      [true, false],
      [false, true],
    ])
    expect(drawVisited(visited)).toBe('x .\n. x')
  })
})

describe('windingMaze', () => {
  it('has exactly one way between any two squares', () => {
    for (const size of [3, 8]) {
      const maze = windingMaze(size)
      expect(countOpenings(maze)).toBe(size * size - 1)
      const walk = carveWalk(maze, Math.random)
      expect(new Set(walk.map(key)).size).toBe(size * size)
    }
  })
})

describe('carveWalk', () => {
  it('goes to every square through the openings, and stops at the last one', () => {
    const maze = carveMaze(8, seededRandom(1))
    const walk = carveWalk(maze, seededRandom(2))
    expect(walk[0]).toEqual(START)
    expect(new Set(walk.map(key)).size).toBe(64)
    expect(new Set(walk.slice(0, -1).map(key)).size).toBe(63)
    expect(walk.length).toBeLessThan(2 * 64 - 1)
    for (let i = 1; i < walk.length; i++) {
      const [a, b] = [walk[i - 1], walk[i]]
      expect(Math.abs(a.col - b.col) + Math.abs(a.row - b.row)).toBe(1)
    }
  })

  it('goes straight down a corridor without coming back', () => {
    expect(carveWalk(windingMaze(4), Math.random)).toHaveLength(16)
  })

  it('stays at the start of a maze with every wall up', () => {
    expect(carveWalk(closedMaze(4), Math.random)).toEqual([START])
    expect(carveWalk([], Math.random)).toEqual([])
  })
})
