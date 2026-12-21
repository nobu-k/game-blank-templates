import {
  boardFrom,
  draw,
  drawCells,
  KEY,
} from '../../src/games/flood/testBoards.ts'
import type { Board, Cell } from '../../src/games/flood/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/flood/game.ts')

const COLOR_NAMES = ['red', 'yellow', 'blue', 'green', 'purple', 'white']

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).sort().join('\n') || 'an empty list'

/** Such as "2 (blue)". */
const describeColor = (color: number) =>
  `${color}${COLOR_NAMES[color] ? ` (${COLOR_NAMES[color]})` : ''}`

/** The cells in the list as # on a grid as big as the board. */
const describeRegionOn = (size: number) => (cells: readonly Cell[]) =>
  `${drawCells(size, cells)}\n(${cells.length} in the list)`

const boardContext = (drawing: string) => [
  { label: 'board (row 0 is the top row)', text: draw(boardFrom(drawing)) },
  { label: 'colors', text: KEY },
]

/**
 * A check of a call on a board. Each call gets its own copy of the board, so
 * a function that changes its board can't spoil the checks after it.
 */
function boardCheck<T>(
  call: string,
  drawing: string,
  run: (board: Board) => T,
  expected: string,
  describe: (result: T) => string = String,
  extra: Check['context'] = [],
): Check {
  return baseCheck(call, () => run(boardFrom(drawing)), expected, describe, [
    ...boardContext(drawing),
    ...(extra ?? []),
  ])
}

/** A check that a function leaves the board it gets as it was. */
function unchangedCheck(
  call: string,
  drawing: string,
  change: (board: Board) => void,
): Check {
  return boardCheck(
    `board after ${call}`,
    drawing,
    (board) => {
      change(board)
      return board
    },
    draw(boardFrom(drawing)),
    draw,
  )
}

/** A `random` that gives these numbers, one after the other, again and again. */
function numbers(...values: number[]): () => number {
  let next = 0
  return () => values[next++ % values.length]
}

/** How many rows a board has, and how many squares in each. */
const describeShape = (board: Board) => {
  const widths = [...new Set(board.map((squares) => squares.length))]
  return `${board.length} rows of ${widths.join(' or ') || 'no'} squares`
}

const sample = `
  0 0 4
  2 0 1
  3 5 1
`

const painted = `
  0 0 1
  2 0 1
  2 2 1
`

const winding = `
  0 0 1 2
  1 0 0 2
  1 1 0 2
  2 0 0 0
`

const ahead = `
  0 1 1 2
  0 2 1 2
  3 3 1 0
  0 0 1 0
`

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'colorAt',
    file: 'step01-colorAt.ts',
    goal: 'Find the color of a square.',
    hint: 'board[row] is a row, and board[row][col] is a square in it. Mind the order: the row comes first.',
    tryIt:
      'The board shows its colors, each with its own mark: diagonal stripes, the same in every game until step 9. Picking a color doesn’t change the board yet.',
    checks: ({ colorAt }) => {
      const look = (cell: Cell, expected: number) =>
        boardCheck(
          `colorAt(board, ${describeCell(cell)})`,
          sample,
          (board) => colorAt(board, cell),
          String(expected),
        )
      return [
        look({ col: 0, row: 0 }, 0),
        look({ col: 2, row: 0 }, 4),
        look({ col: 0, row: 1 }, 2),
        look({ col: 1, row: 2 }, 5),
      ]
    },
  },
  {
    name: 'neighborsOf',
    file: 'step02-neighborsOf.ts',
    goal: 'List the neighbors of a square that are on the board.',
    hint: 'The cell on the left is { col: col - 1, row }. Make a list of all four, then keep the ones on the board with filter: col and row must be at least 0 and less than size.',
    tryIt:
      'The white line around your region now takes in the squares next to the corner that have its color. Picking a color still doesn’t change the board: that’s next.',
    checks: ({ neighborsOf }) => {
      const around = (cell: Cell, size: number, expected: Cell[]) =>
        baseCheck(
          `neighborsOf(${describeCell(cell)}, ${size})`,
          () => neighborsOf(cell, size),
          describeCells(expected),
          describeCells,
        )
      return [
        around({ col: 1, row: 2 }, 4, [
          { col: 1, row: 1 },
          { col: 0, row: 2 },
          { col: 2, row: 2 },
          { col: 1, row: 3 },
        ]),
        around({ col: 0, row: 0 }, 4, [
          { col: 1, row: 0 },
          { col: 0, row: 1 },
        ]),
        around({ col: 3, row: 2 }, 4, [
          { col: 3, row: 1 },
          { col: 2, row: 2 },
          { col: 3, row: 3 },
        ]),
        around({ col: 3, row: 3 }, 4, [
          { col: 3, row: 2 },
          { col: 2, row: 3 },
        ]),
        around({ col: 0, row: 0 }, 1, []),
      ]
    },
  },
  {
    name: 'recolor',
    file: 'step03-recolor.ts',
    goal: 'Paint a list of squares in one color, on a new board.',
    hint: 'After const next = board.map((squares) => [...squares]), next is a copy that you may change: next[row][col] = color. Changing board itself would change the board that Restart goes back to.',
    tryIt:
      'Pick a color with the buttons, the keys 1 to 6, or by clicking a square: the squares inside the white line take it. But the region never gets past the squares next to the corner. You’ll fix that next.',
    checks: ({ recolor }) => {
      const paint = (cells: Cell[], color: number, expected: string) =>
        boardCheck(
          `recolor(board, cells, ${color})`,
          painted,
          (board) => recolor(board, cells, color),
          expected,
          draw,
          [{ label: 'cells', text: describeCells(cells) }],
        )
      return [
        paint(
          [
            { col: 0, row: 0 },
            { col: 1, row: 0 },
            { col: 1, row: 1 },
          ],
          3,
          '3 3 1\n2 3 1\n2 2 1',
        ),
        paint(
          [
            { col: 2, row: 0 },
            { col: 2, row: 1 },
            { col: 2, row: 2 },
          ],
          0,
          '0 0 0\n2 0 0\n2 2 0',
        ),
        paint([], 5, draw(boardFrom(painted))),
        unchangedCheck(
          'recolor(board, [{ col: 0, row: 0 }], 4)',
          painted,
          (board) => recolor(board, [{ col: 0, row: 0 }], 4),
        ),
      ]
    },
  },
  {
    name: 'region',
    file: 'step04-region.ts',
    goal: 'Find every square connected to the top-left corner by its color.',
    hint: 'Two cells are the same when both their col and their row are equal. cells.some((each) => each.col === cell.col && each.row === cell.row) tells you whether the list has one like cell. (cells.includes(cell) won’t do: it looks for that very object.) neighborsOf(cell, board.length) gives you the neighbors.',
    tryIt:
      'Pick colors one after the other: your region floods across the board, stripe by stripe. This is Flood!',
    checks: ({ region }) => {
      const find = (drawing: string, expected: string, count: number) =>
        boardCheck(
          'region(board)',
          drawing,
          (board) => region(board),
          `${expected}\n(${count} in the list)`,
          describeRegionOn(boardFrom(drawing).length),
        )
      return [
        find(winding, '# # . .\n. # # .\n. . # .\n. # # #', 8),
        find('4 4 4\n4 4 4\n4 4 4', '# # #\n# # #\n# # #', 9),
        find('2 2 2\n2 0 2\n2 2 2', '# # #\n# . #\n# # #', 8),
        find('3 1\n1 3', '# .\n. .', 1),
      ]
    },
  },
  {
    name: 'isOneColor',
    file: 'step05-isOneColor.ts',
    goal: 'Find out whether the whole board has one color.',
    hint: 'board.flat() puts all the rows together in one long list, and list.every((color) => …) is true when your test is true for every item. Or count your region: a board has board.length * board.length squares.',
    tryIt:
      'Fill the whole board: you win, and Best keeps your fewest moves for each size. The small board is quickest.',
    checks: ({ isOneColor }) => {
      const on = (drawing: string, expected: boolean) =>
        boardCheck(
          'isOneColor(board)',
          drawing,
          (board) => isOneColor(board),
          String(expected),
        )
      return [
        on('2 2\n2 2', true),
        on('2 2\n2 1', false),
        on('1 2 2\n2 2 2\n2 2 2', false),
        on('4', true),
      ]
    },
  },
  {
    name: 'movesLeft',
    file: 'step06-movesLeft.ts',
    goal: 'Work out how many moves are left.',
    hint: 'Subtract the moves you made from the limit.',
    tryIt:
      'The Left number counts down. Pick two colors again and again, and run out on purpose: then Try again starts the same board over.',
    checks: ({ movesLeft }) =>
      [
        [0, 25, 25],
        [7, 25, 18],
        [25, 25, 0],
        [5, 19, 14],
      ].map(([moves, limit, left]) =>
        baseCheck(
          `movesLeft(${moves}, ${limit})`,
          () => movesLeft(moves, limit),
          String(left),
        ),
      ),
  },
  {
    name: 'regionSizeAfter',
    file: 'step07-regionSizeAfter.ts',
    goal: 'Count the squares your region would have after picking a color.',
    hint: 'recolor(board, region(board), color) is the board after the move. Find the region on that board, and return its length.',
    tryIt:
      'Point at a color button or at a square: the line under the board says how big your region would grow.',
    checks: ({ regionSizeAfter }) => {
      const after = (color: number, expected: number) =>
        boardCheck(
          `regionSizeAfter(board, ${color})`,
          ahead,
          (board) => regionSizeAfter(board, color),
          String(expected),
        )
      return [
        after(1, 7),
        after(3, 4),
        after(0, 2),
        unchangedCheck('regionSizeAfter(board, 1)', ahead, (board) =>
          regionSizeAfter(board, 1),
        ),
      ]
    },
  },
  {
    name: 'bestColor',
    file: 'step08-bestColor.ts',
    goal: 'Find the color that grows your region the most.',
    hint: 'for (let color = 1; color < COLORS; color++) goes through the other colors. Use > rather than >= to compare, so that on a tie the lower color stays.',
    tryIt:
      'Press Hint: it marks the color that grows your region the most. Follow the hints for a whole game: do they get you there within the moves?',
    checks: ({ bestColor }) => {
      const best = (drawing: string, expected: number) =>
        boardCheck(
          'bestColor(board)',
          drawing,
          (board) => bestColor(board),
          describeColor(expected),
          describeColor,
        )
      return [
        best(ahead, 1),
        best('0 1\n2 0', 1),
        best('3 0 0\n3 3 0\n2 2 0', 0),
        best('0 5\n5 5', 5),
      ]
    },
  },
  {
    name: 'randomBoard',
    file: 'step09-randomBoard.ts',
    goal: 'Make a board of random colors.',
    hint: 'Math.floor(random() * colors) is a random color. Two for loops, one inside the other, can push colors into a row and rows into the board. Or Array.from({ length: size }, () => …) makes a list of size things, each one made by the function you give it.',
    tryIt:
      'Press New game: every board is different now. Can you flood one within the moves? Try the other sizes too.',
    checks: ({ randomBoard }) => [
      baseCheck(
        'randomBoard(2, 6, () => 0)',
        () => randomBoard(2, 6, () => 0),
        '0 0\n0 0',
        draw,
      ),
      baseCheck(
        'randomBoard(2, 3, () => 0.99)',
        () => randomBoard(2, 3, () => 0.99),
        '2 2\n2 2',
        draw,
      ),
      baseCheck(
        'randomBoard(3, 6, random), where random() gives 0, 0.2, 0.4, 0.6, 0.8 and 0.99',
        () => randomBoard(3, 6, numbers(0, 0.2, 0.4, 0.6, 0.8, 0.99)),
        '0 1 2\n3 4 5\n0 1 2',
        draw,
      ),
      baseCheck(
        'randomBoard(14, 6, Math.random)',
        () => randomBoard(14, 6, Math.random),
        '14 rows of 14 squares',
        describeShape,
      ),
    ],
  },
]
