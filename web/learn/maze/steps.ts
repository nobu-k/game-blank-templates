import {
  drawMaze,
  drawVisited,
  mazeFrom,
  visitedFrom,
} from '../../src/games/maze/drawings.ts'
import { START } from '../../src/games/maze/types.ts'
import type {
  Cell,
  Direction,
  Maze,
  Visited,
} from '../../src/games/maze/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/maze/game.ts')

const describeCell = (cell: Cell | undefined) =>
  cell ? `{ col: ${cell.col}, row: ${cell.row} }` : 'undefined'

/** One square per line, in the order they come in. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).join('\n') || 'an empty list'

const describeDirection = (direction: Direction | undefined) =>
  direction === undefined ? 'undefined' : `'${direction}'`

const sameCell = (a: Cell, b: Cell) => a.col === b.col && a.row === b.row

/** Marks some squares of a drawing with a letter. */
const marking =
  (marks: [Cell, string][]) =>
  (cell: Cell): string =>
    marks.find(([each]) => sameCell(each, cell))?.[1] ?? ''

/** The same drawing as `drawMaze` makes, with its indentation taken off. */
const tidy = (drawing: string) => drawMaze(mazeFrom(drawing))

/** A maze as the guide shows it, with notes for the marks in it. */
function mazeContext(
  drawing: string,
  marks: [Cell, string][] = [],
  notes = '',
): Check['context'] {
  return [
    {
      label: notes ? `maze (${notes})` : 'maze',
      text: drawMaze(mazeFrom(drawing), marking(marks)),
    },
  ]
}

/** How a maze comes out, with a word about the walls only one side has. */
function describeMaze(maze: Maze): string {
  const drawing = drawMaze(maze)
  return drawing.includes('?')
    ? `${drawing}\n(? is a wall that only one of its two squares has)`
    : drawing
}

/**
 * A check of a call on a maze. Each call gets its own copy of the maze, so
 * a function that changes its maze can't spoil the checks after it.
 */
function mazeCheck<T>(
  call: string,
  drawing: string,
  run: (maze: Maze) => T,
  expected: string,
  describe: (result: T) => string = String,
  context: Check['context'] = mazeContext(drawing),
): Check {
  return baseCheck(
    call,
    () => run(mazeFrom(drawing)),
    expected,
    describe,
    context,
  )
}

/** A `random` that gives these numbers, one after the other, again and again. */
function numbers(...values: number[]): () => number {
  let next = 0
  return () => values[next++ % values.length]
}

/**
 * `random`, but a carving that calls it far too often stops with an error,
 * where one without a limit would freeze the page.
 */
function limited(random: () => number, size: number): () => number {
  const limit = 4 * size * size
  let calls = 0
  return () => {
    calls++
    if (calls > limit) {
      throw new Error(
        `Stopped: random() was called more than ${limit} times. Does carveMaze mark every square it carves to as visited?`,
      )
    }
    return random()
  }
}

/**
 * The maze, counting how often its squares are read. A search that goes back
 * and forth forever stops with an error then, instead of freezing the page.
 */
function watched(maze: Maze): Maze {
  const limit = 40 * maze.length * maze.length
  let reads = 0
  const handler: ProxyHandler<object[]> = {
    get(target, key, receiver) {
      if (typeof key === 'string' && /^\d+$/.test(key) && ++reads > limit) {
        throw new Error(
          `Stopped: shortestWay looked at the maze more than ${limit} times. Does it mark each square as seen when it puts it in the queue?`,
        )
      }
      return Reflect.get(target, key, receiver)
    },
  }
  return new Proxy(
    maze.map((squares) => new Proxy([...squares], handler)),
    handler,
  ) as Maze
}

/**
 * How many openings a maze has between its squares, and how many squares
 * can be reached from the start. A maze with exactly one way between any two
 * squares has one opening fewer than it has squares, and reaches them all.
 */
function describeShape(maze: Maze): string {
  const size = maze.length
  const isOpen = (cell: Cell, next: Cell, side: Direction, back: Direction) =>
    maze[cell.row]?.[cell.col]?.[side] === false &&
    maze[next.row]?.[next.col]?.[back] === false
  let openings = 0
  let oneSided = 0
  maze.forEach((squares, row) =>
    squares.forEach((walls, col) => {
      const right = maze[row][col + 1]
      const down = maze[row + 1]?.[col]
      if (right && walls.right !== right.left) oneSided++
      else if (right && !walls.right) openings++
      if (down && walls.down !== down.up) oneSided++
      else if (down && !walls.down) openings++
    }),
  )
  const seen = new Set([`${START.col},${START.row}`])
  const queue = [START]
  for (let i = 0; i < queue.length; i++) {
    const cell = queue[i]
    const steps: [Cell, Direction, Direction][] = [
      [{ col: cell.col, row: cell.row - 1 }, 'up', 'down'],
      [{ col: cell.col + 1, row: cell.row }, 'right', 'left'],
      [{ col: cell.col, row: cell.row + 1 }, 'down', 'up'],
      [{ col: cell.col - 1, row: cell.row }, 'left', 'right'],
    ]
    for (const [next, side, back] of steps) {
      const key = `${next.col},${next.row}`
      if (!seen.has(key) && isOpen(cell, next, side, back)) {
        seen.add(key)
        queue.push(next)
      }
    }
  }
  return [
    `${openings} openings between squares`,
    `${seen.size} of ${size * size} squares reached from the start`,
    ...(oneSided > 0 ? [`${oneSided} walls on one side only`] : []),
  ].join('\n')
}

/** A way as numbers on the maze, from 0 where it starts. */
const describeWayOn = (drawing: string) => (way: readonly Cell[]) => {
  const maze = mazeFrom(drawing)
  // A square that comes up twice shows the number it got last.
  const numberAt = (cell: Cell) => {
    const index = way.findLastIndex((each) => sameCell(each, cell))
    return index < 0 ? '' : String(index % 100)
  }
  const outside = way.filter((cell) => maze[cell.row]?.[cell.col] === undefined)
  return [
    drawMaze(maze, numberAt),
    `(${way.length} ${way.length === 1 ? 'square' : 'squares'})`,
    ...(outside.length > 0
      ? [`outside the maze: ${outside.map(describeCell).join(', ')}`]
      : []),
  ].join('\n')
}

const OPEN = `
  +---+---+---+
  |       |   |
  +---+   +   +
  |       |   |
  +   +---+   +
  |           |
  +---+---+---+
`

const HALF_CARVED = `
  +---+---+---+
  |       |   |
  +---+---+   +
  |   |   |   |
  +---+---+---+
  |   |   |   |
  +---+---+---+
`

/** A way round a closed square in the middle. */
const RING = `
  +---+---+---+
  |           |
  +   +---+   +
  |   |   |   |
  +   +---+   +
  |           |
  +---+---+---+
`

const WINDING = `
  +---+---+---+---+
  |               |
  +---+---+---+   +
  |               |
  +   +---+---+---+
  |               |
  +---+---+---+   +
  |               |
  +---+---+---+---+
`

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'neighbor',
    file: 'step01-neighbor.ts',
    goal: 'Find the square next to a square, in one of four directions.',
    hint: "Write one if for each direction, such as if (direction === 'up'), and return a new object from each: { col: cell.col, row: cell.row - 1 } is the square above.",
    tryIt:
      'Press an arrow key or W A S D, or swipe on the maze: you move! Right through the walls, though, and even off the maze. Press New maze to get back in.',
    checks: ({ neighbor }) => {
      const next = (cell: Cell, direction: Direction, expected: Cell) =>
        baseCheck(
          `neighbor(${describeCell(cell)}, '${direction}')`,
          () => neighbor({ ...cell }, direction),
          describeCell(expected),
          describeCell,
        )
      return [
        next({ col: 3, row: 2 }, 'up', { col: 3, row: 1 }),
        next({ col: 3, row: 2 }, 'right', { col: 4, row: 2 }),
        next({ col: 3, row: 2 }, 'down', { col: 3, row: 3 }),
        next({ col: 0, row: 0 }, 'left', { col: -1, row: 0 }),
        baseCheck(
          "cell after neighbor(cell, 'down'), where cell is { col: 3, row: 2 }",
          () => {
            const cell = { col: 3, row: 2 }
            neighbor(cell, 'down')
            return cell
          },
          describeCell({ col: 3, row: 2 }),
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'directionTo',
    file: 'step02-directionTo.ts',
    goal: 'Find which way a square right next to another one is.',
    hint: 'Loop over DIRECTIONS with for (const direction of DIRECTIONS). Two squares are the same when both their col and their row are equal; === on the objects themselves is only true for the very same object.',
    tryIt:
      'Click or tap a square right next to you: you step there. The mouse pointer turns into a hand over the squares you can step to.',
    checks: ({ directionTo }) => {
      const from = { col: 2, row: 2 }
      const around = [
        { col: 2, row: 1 },
        { col: 3, row: 2 },
        { col: 2, row: 3 },
        { col: 1, row: 2 },
      ]
      const away = (to: Cell, where: string) =>
        baseCheck(
          `directionTo(${describeCell(from)}, ${describeCell(to)}), ${where}`,
          () => directionTo({ ...from }, { ...to }),
          'undefined',
          describeDirection,
        )
      return [
        baseCheck(
          `directionTo(${describeCell(from)}, to) for each square around it: ${around.map(describeCell).join(', ')}`,
          () =>
            around.map((to) =>
              describeDirection(directionTo({ ...from }, to)),
            ),
          "'up', 'right', 'down', 'left'",
          (results) => results.join(', '),
        ),
        away({ col: 3, row: 3 }, 'which is diagonal'),
        away({ col: 2, row: 4 }, 'which is two squares away'),
        away({ col: 2, row: 2 }, 'which is the same square'),
      ]
    },
  },
  {
    name: 'isInside',
    file: 'step03-isInside.ts',
    goal: 'Find out whether a square is in the maze.',
    hint: '&& means “and”. A square is inside when its col is 0 or more and less than size, and the same for its row.',
    tryIt:
      'Walk to the edge of the maze: you stop there now, and the marker bumps into it. You still walk through the walls inside, though.',
    checks: ({ isInside }) => {
      const corners = [
        { col: 0, row: 0 },
        { col: 4, row: 0 },
        { col: 0, row: 4 },
        { col: 4, row: 4 },
      ]
      const outside = (cell: Cell, where: string) =>
        baseCheck(
          `isInside(${describeCell(cell)}, 5), ${where}`,
          () => isInside({ ...cell }, 5),
          'false',
        )
      return [
        baseCheck(
          `isInside(cell, 5) for each corner: ${corners.map(describeCell).join(', ')}`,
          () => corners.map((cell) => isInside(cell, 5)),
          'true, true, true, true',
          (results) => results.join(', '),
        ),
        outside({ col: 5, row: 2 }, 'right of the maze'),
        outside({ col: 2, row: 5 }, 'below the maze'),
        outside({ col: -1, row: 4 }, 'left of the maze'),
        outside({ col: 2, row: -1 }, 'above the maze'),
      ]
    },
  },
  {
    name: 'canStep',
    file: 'step04-canStep.ts',
    goal: 'Find out whether a wall is in the way.',
    hint: 'maze[cell.row][cell.col] is the square. walls[direction] reads the side that direction names: it’s walls.up when direction is \'up\'. Then ! turns true into false and false into true.',
    tryIt:
      'Walls stop you now. Follow the winding corridor down to the flag. It’s quickest if you hold the arrow keys.',
    checks: ({ canStep }) => {
      const step = (cell: Cell, direction: Direction, expected: boolean) =>
        mazeCheck(
          `canStep(maze, ${describeCell(cell)}, '${direction}')`,
          OPEN,
          (maze) => canStep(maze, { ...cell }, direction),
          String(expected),
          String,
          mazeContext(OPEN, [[cell, '@']], '@ is the square'),
        )
      return [
        step({ col: 0, row: 0 }, 'right', true),
        step({ col: 0, row: 0 }, 'down', false),
        step({ col: 2, row: 0 }, 'down', true),
        step({ col: 1, row: 1 }, 'right', false),
        step({ col: 0, row: 0 }, 'up', false),
      ]
    },
  },
  {
    name: 'isAtExit',
    file: 'step05-isAtExit.ts',
    goal: 'Find out whether a square is the exit, in the bottom-right corner.',
    hint: 'The last column is size - 1, and so is the last row. Compare both, with && in between.',
    tryIt:
      'Reach the flag: you made it! The clock stops, and Best keeps your fastest time for each size.',
    checks: ({ isAtExit }) =>
      (
        [
          [{ col: 7, row: 7 }, 8, true],
          [{ col: 0, row: 0 }, 8, false],
          [{ col: 7, row: 0 }, 8, false],
          [{ col: 0, row: 7 }, 8, false],
          [{ col: 13, row: 13 }, 14, true],
        ] as const
      ).map(([cell, size, expected]) =>
        baseCheck(
          `isAtExit(${describeCell(cell)}, ${size})`,
          () => isAtExit({ ...cell }, size),
          String(expected),
        ),
      ),
  },
  {
    name: 'unvisitedNeighbors',
    file: 'step06-unvisitedNeighbors.ts',
    goal: 'List the squares next to a square that are in the maze and not visited yet.',
    hint: 'DIRECTIONS.map((direction) => neighbor(cell, direction)) is the list of all four, in the right order. Then filter it: keep a square if isInside(square, size) && !visited[square.row][square.col]. With && the second part is only read when the first is true.',
    tryIt:
      'Walk around: little arrows next to you point into the squares you haven’t been to yet. Handy at a fork!',
    checks: ({ unvisitedNeighbors }) => {
      const some = `
        x x .
        . x .
        . . .
      `
      const none = `
        . . .
        . . .
        . . .
      `
      const all = `
        x x x
        x x x
        x x x
      `
      const find = (
        cell: Cell,
        drawing: string,
        expected: Cell[],
        where: string,
      ) =>
        baseCheck(
          `unvisitedNeighbors(${describeCell(cell)}, visited, 3), where ${where}`,
          () => unvisitedNeighbors({ ...cell }, visitedFrom(drawing), 3),
          describeCells(expected),
          describeCells,
          visitedContext(visitedFrom(drawing), cell),
        )
      return [
        find(
          { col: 1, row: 1 },
          some,
          [
            { col: 2, row: 1 },
            { col: 1, row: 2 },
            { col: 0, row: 1 },
          ],
          'the square above is visited',
        ),
        find(
          { col: 0, row: 0 },
          none,
          [
            { col: 1, row: 0 },
            { col: 0, row: 1 },
          ],
          'it’s the top-left corner',
        ),
        find(
          { col: 2, row: 2 },
          none,
          [
            { col: 2, row: 1 },
            { col: 1, row: 2 },
          ],
          'it’s the bottom-right corner',
        ),
        find({ col: 1, row: 1 }, all, [], 'every square is visited'),
        baseCheck(
          'visited after unvisitedNeighbors({ col: 1, row: 1 }, visited, 3)',
          () => {
            const visited = visitedFrom(some)
            unvisitedNeighbors({ col: 1, row: 1 }, visited, 3)
            return visited
          },
          drawVisited(visitedFrom(some)),
          (visited) => drawVisited(visited),
        ),
      ]
    },
  },
  {
    name: 'removeWall',
    file: 'step07-removeWall.ts',
    goal: 'Knock down the wall between two squares, on both sides.',
    hint: 'First const direction = directionTo(a, b), and return maze if that’s undefined. Then copy the maze, set next[a.row][a.col] to a copy of that square without the wall on its direction side, and do the same for b with OPPOSITE[direction].',
    tryIt:
      'Press New maze and watch the digger: the walls come down behind it now, one by one. It still digs the same maze every time.',
    checks: ({ removeWall }) => {
      const knock = (a: Cell, b: Cell, expected: string, where = '') =>
        mazeCheck(
          `removeWall(maze, ${describeCell(a)}, ${describeCell(b)})${where}`,
          HALF_CARVED,
          (maze) => removeWall(maze, { ...a }, { ...b }),
          tidy(expected),
          describeMaze,
          mazeContext(
            HALF_CARVED,
            [
              [a, 'a'],
              [b, 'b'],
            ],
            'a and b are the squares',
          ),
        )
      return [
        knock(
          { col: 0, row: 1 },
          { col: 1, row: 1 },
          `
            +---+---+---+
            |       |   |
            +---+---+   +
            |       |   |
            +---+---+---+
            |   |   |   |
            +---+---+---+
          `,
        ),
        knock(
          { col: 1, row: 2 },
          { col: 1, row: 1 },
          `
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+   +---+
            |   |   |   |
            +---+---+---+
          `,
          ', where b is above a',
        ),
        knock(
          { col: 2, row: 2 },
          { col: 1, row: 2 },
          `
            +---+---+---+
            |       |   |
            +---+---+   +
            |   |   |   |
            +---+---+---+
            |   |       |
            +---+---+---+
          `,
          ', where b is left of a',
        ),
        knock(
          { col: 0, row: 1 },
          { col: 1, row: 2 },
          HALF_CARVED,
          ', where they are diagonal',
        ),
        mazeCheck(
          'maze after removeWall(maze, { col: 0, row: 1 }, { col: 1, row: 1 })',
          HALF_CARVED,
          (maze) => {
            removeWall(maze, { col: 0, row: 1 }, { col: 1, row: 1 })
            return maze
          },
          tidy(HALF_CARVED),
          describeMaze,
        ),
      ]
    },
  },
  {
    name: 'carveMaze',
    file: 'step08-carveMaze.ts',
    goal: 'Carve a new random maze, depth-first, with a stack.',
    hint: 'Inside the loop: const cell = stack[stack.length - 1] and const neighbors = unvisitedNeighbors(cell, visited, size). If neighbors.length is 0, stack.pop(). Otherwise pick next, then maze = removeWall(maze, cell, next), visited[next.row][next.col] = true and stack.push(next).',
    tryIt:
      'Every round has a new maze now! Watch the digger go deep, back up at dead ends, and dig on. Try the bigger sizes too.',
    checks: ({ carveMaze }) => {
      const carve = (
        size: number,
        random: () => number,
        about: string,
        expected: string,
      ) =>
        baseCheck(
          `carveMaze(${size}, ${about}`,
          () => carveMaze(size, limited(random, size)),
          tidy(expected),
          describeMaze,
        )
      return [
        carve(
          3,
          () => 0,
          '() => 0), which always picks the first neighbor in the list',
          `
            +---+---+---+
            |           |
            +---+---+   +
            |       |   |
            +   +   +   +
            |   |       |
            +---+---+---+
          `,
        ),
        carve(
          3,
          () => 0.99,
          '() => 0.99), which always picks the last neighbor',
          `
            +---+---+---+
            |   |       |
            +   +   +---+
            |   |       |
            +   +---+   +
            |           |
            +---+---+---+
          `,
        ),
        carve(
          4,
          numbers(0.5, 0.1, 0.9, 0.3, 0.7),
          'random), where random() gives 0.5, 0.1, 0.9, 0.3, 0.7 in turn',
          `
            +---+---+---+---+
            |   |           |
            +   +---+   +   +
            |       |   |   |
            +---+   +---+   +
            |   |       |   |
            +   +---+   +   +
            |               |
            +---+---+---+---+
          `,
        ),
        baseCheck(
          'carveMaze(8, random), where random() gives 0.12, 0.81, 0.47, 0.33, 0.95, 0.6 in turn',
          () =>
            carveMaze(
              8,
              limited(numbers(0.12, 0.81, 0.47, 0.33, 0.95, 0.6), 8),
            ),
          '63 openings between squares\n64 of 64 squares reached from the start',
          describeShape,
        ),
      ]
    },
  },
  {
    name: 'shortestWay',
    file: 'step09-shortestWay.ts',
    goal: 'Find the shortest way between two squares, breadth-first, with a queue.',
    hint: 'Inside the loop over the queue: for (const direction of DIRECTIONS) { … }. The square there is neighbor(cell, direction), and you may go there if canStep(maze, cell, direction) && !seen[next.row][next.col].',
    tryIt:
      'Press Show way: dots lead from you to the flag, and follow you as you walk. A round with Show way doesn’t count for Best, though.',
    checks: ({ shortestWay }) => {
      const find = (
        drawing: string,
        from: Cell,
        to: Cell,
        expected: Cell[],
        where = '',
      ) =>
        mazeCheck(
          `shortestWay(maze, ${describeCell(from)}, ${describeCell(to)})${where}`,
          drawing,
          (maze) => shortestWay(watched(maze), { ...from }, { ...to }),
          describeWayOn(drawing)(expected),
          describeWayOn(drawing),
          mazeContext(
            drawing,
            sameCell(from, to)
              ? [[from, 'A']]
              : [
                  [from, 'A'],
                  [to, 'B'],
                ],
            sameCell(from, to) ? 'A is from and to' : 'A is from, B is to',
          ),
        )
      return [
        find(WINDING, { col: 0, row: 0 }, { col: 3, row: 3 }, [
          { col: 0, row: 0 },
          { col: 1, row: 0 },
          { col: 2, row: 0 },
          { col: 3, row: 0 },
          { col: 3, row: 1 },
          { col: 2, row: 1 },
          { col: 1, row: 1 },
          { col: 0, row: 1 },
          { col: 0, row: 2 },
          { col: 1, row: 2 },
          { col: 2, row: 2 },
          { col: 3, row: 2 },
          { col: 3, row: 3 },
        ]),
        find(
          RING,
          { col: 1, row: 0 },
          { col: 2, row: 2 },
          [
            { col: 1, row: 0 },
            { col: 2, row: 0 },
            { col: 2, row: 1 },
            { col: 2, row: 2 },
          ],
          ', where there are two ways round',
        ),
        find(
          RING,
          { col: 1, row: 0 },
          { col: 0, row: 2 },
          [
            { col: 1, row: 0 },
            { col: 0, row: 0 },
            { col: 0, row: 1 },
            { col: 0, row: 2 },
          ],
          ', where there are two ways round',
        ),
        find(
          RING,
          { col: 2, row: 1 },
          { col: 2, row: 1 },
          [{ col: 2, row: 1 }],
          ', the same square',
        ),
        find(
          RING,
          { col: 1, row: 1 },
          { col: 2, row: 2 },
          [],
          ', where walls shut A in',
        ),
      ]
    },
  },
]

/** The visited grid of a check, with the square it's about. */
function visitedContext(visited: Visited, cell: Cell): Check['context'] {
  return [
    {
      label: 'visited (x is visited, @ is the square)',
      text: drawVisited(visited, (each) =>
        sameCell(each, cell) ? '@' : undefined,
      ),
    },
  ]
}
