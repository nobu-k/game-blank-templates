import {
  draw,
  drawLine,
  gridFrom,
  KEY,
  lineFrom,
} from '../../src/games/nonogram/grids.ts'
import type {
  Cell,
  Clues,
  Grid,
  Line,
  Mark,
} from '../../src/games/nonogram/types.ts'
import { check } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/nonogram/game.ts')

const key = { label: 'key', text: KEY }

const showGrid = (drawing: string) => [
  { label: 'grid (row 0 is the top row)', text: draw(gridFrom(drawing)) },
  key,
]

const describeMark = (mark: Mark) =>
  typeof mark === 'string' ? `'${mark}'` : String(mark)

const describeLine = (line: Line) =>
  Array.isArray(line)
    ? drawLine(line) || 'an empty list'
    : String(line)

const describeRuns = (runs: readonly number[]) =>
  Array.isArray(runs) ? `[${runs.join(', ')}]` : String(runs)

const describeGrid = (grid: Grid) =>
  Array.isArray(grid) && grid.every(Array.isArray)
    ? draw(grid) || 'an empty list'
    : String(grid)

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** Draws a 5 × 5 corner of the grid with `symbol(col, row)` in each square. */
const drawCorner = (symbol: (col: number, row: number) => string) =>
  Array.from({ length: 5 }, (_, row) =>
    Array.from({ length: 5 }, (_, col) => symbol(col, row)).join(' '),
  ).join('\n')

/** The cells in a list as #, and how many there are. */
const describeCells = (cells: readonly Cell[]) => {
  if (!Array.isArray(cells)) return String(cells)
  const has = (col: number, row: number) =>
    cells.some((cell) => cell?.col === col && cell?.row === row)
  const isDrawn = (cell: Cell) =>
    cell?.col >= 0 && cell.col < 5 && cell.row >= 0 && cell.row < 5
  const outside = cells.filter((cell) => !isDrawn(cell)).length
  const notDrawn = outside > 0 ? `, ${outside} not drawn` : ''
  const drawing = drawCorner((col, row) => (has(col, row) ? '#' : '.'))
  return `${drawing}\n(${cells.length} in the list${notDrawn})`
}

const describeClue = (clue: readonly number[]) => clue.join(' ') || '0'
const describeClues = ({ rows, columns }: Clues) =>
  [
    `rows: ${rows.map(describeClue).join(' | ')}`,
    `columns: ${columns.map(describeClue).join(' | ')}`,
  ].join('\n')

/** A random() that gives these numbers, over and over. */
const numbers = (...values: number[]) => {
  let index = 0
  return () => values[index++ % values.length]
}

const marks = `
  # . x
  . # #
  . . #
`

const lines = `
  # # . x
  . # . .
  x . # #
  # . . #
`

/** A 3 × 3 picture with its clues, and grids to compare with them. */
const clues3: Clues = {
  rows: [[2], [1], [3]],
  columns: [[1, 1], [3], [1]],
}
/** The clues of two squares on a diagonal, which fit either diagonal. */
const diagonal: Clues = { rows: [[1], [1]], columns: [[1], [1]] }

/** New lists of the same clues, so each check gets its own. */
const copyOf = ({ rows, columns }: Clues): Clues => ({
  rows: rows.map((clue) => [...clue]),
  columns: columns.map((clue) => [...clue]),
})

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'cellAt',
    file: 'step01-cellAt.ts',
    goal: 'Find the mark in a square of the grid.',
    hint: "grid[cell.row] is the row, and grid[cell.row][cell.col] the mark in it. Past the edge, grid[cell.row] is undefined, and reading from that crashes. Writing ?.[cell.col] instead of [cell.col] prevents it, and ?? 'empty' after it turns undefined into 'empty'.",
    tryIt:
      'Click some squares: they fill in. Filled squares that touch join up. Clicking again does nothing yet, but right-clicking crosses a square out.',
    checks: ({ cellAt }) => {
      const at = (col: number, row: number, expected: Mark) =>
        check(
          `cellAt(grid, { col: ${col}, row: ${row} })`,
          () => cellAt(gridFrom(marks), { col, row }),
          describeMark(expected),
          describeMark,
          showGrid(marks),
        )
      return [
        at(0, 0, 'filled'),
        at(2, 0, 'crossed'),
        at(2, 1, 'filled'),
        at(0, 3, 'empty'),
        at(-1, 0, 'empty'),
      ]
    },
  },
  {
    name: 'nextMark',
    file: 'step02-nextMark.ts',
    goal: 'Go round from empty to filled to crossed out, and back to empty.',
    hint: "Two ifs: if (mark === 'empty') return 'filled'. Then one more for 'filled'. Whatever is left is 'crossed', which goes back to 'empty'.",
    tryIt:
      'Click a square a few times: filled, crossed out, empty, and round again. Right-click goes straight to a cross.',
    checks: ({ nextMark }) =>
      (
        [
          ['empty', 'filled'],
          ['filled', 'crossed'],
          ['crossed', 'empty'],
        ] as const
      ).map(([mark, next]) =>
        check(
          `nextMark('${mark}')`,
          () => nextMark(mark),
          describeMark(next),
          describeMark,
        ),
      ),
  },
  {
    name: 'rowOf',
    file: 'step03-rowOf.ts',
    goal: 'Take one row out of the grid.',
    hint: 'The grid is a list of rows, so this takes one line of code.',
    tryIt:
      'Numbers appear beside the rows. For now, each one counts the filled squares in that row of the hidden picture.',
    checks: ({ rowOf }) =>
      [0, 2, 3].map((row) =>
        check(
          `rowOf(grid, ${row})`,
          () => rowOf(gridFrom(lines), row),
          drawLine(gridFrom(lines)[row]),
          describeLine,
          showGrid(lines),
        ),
      ),
  },
  {
    name: 'columnOf',
    file: 'step04-columnOf.ts',
    goal: 'Take one column out of the grid.',
    hint: 'grid.map((line) => …) goes through the rows, and makes a new list of whatever you return for each of them. Return the mark in column col of that row.',
    tryIt:
      'Numbers appear above the columns too. Each square now has a number for its row and one for its column. Can you fill in the picture?',
    checks: ({ columnOf }) =>
      [
        [0, '# . x #'],
        [1, '# # . .'],
        [3, 'x . # #'],
      ].map(([col, expected]) =>
        check(
          `columnOf(grid, ${col})`,
          () => columnOf(gridFrom(lines), Number(col)),
          String(expected),
          describeLine,
          showGrid(lines),
        ),
      ),
  },
  {
    name: 'runsOf',
    file: 'step05-runsOf.ts',
    goal: 'List the lengths of the runs of filled squares in a line.',
    hint: 'Follow the plan in the comment. If [2, 1] comes out as [2], the last run is missing: that’s point 3. If you get [0, 2, 0, 1], push only runs that are more than 0.',
    tryIt:
      'The numbers are real clues now: 2 1 means a run of 2 filled squares, then at least one gap, then a run of 1. This is a nonogram! Try a 10 × 10 picture.',
    checks: ({ runsOf }) =>
      (
        [
          ['# # . #', [2, 1]],
          ['. . # #', [2]],
          ['# x # # .', [1, 2]],
          ['. x . .', []],
          ['# # # # #', [5]],
        ] as const
      ).map(([drawing, expected]) =>
        check(
          `runsOf(line) for ${drawing}`,
          () => runsOf(lineFrom(drawing)),
          describeRuns(expected),
          describeRuns,
          [{ label: 'line', text: drawing }, key],
        ),
      ),
  },
  {
    name: 'lineDone',
    file: 'step06-lineDone.ts',
    goal: 'Tell whether the runs of a line match its clue.',
    hint: 'First check that runsOf(line) has as many numbers as clue: compare their length. Then check them one by one, in a loop or with every((run, index) => …). Or turn both into text with join and compare that.',
    tryIt:
      'Fill a row so it matches its numbers: they turn grey. Add a square too many and they light up again.',
    checks: ({ lineDone }) =>
      (
        [
          ['# # . # .', [2, 1], true],
          ['# . # # .', [2, 1], false],
          ['# # # x #', [3], false],
          ['# . . . .', [1, 1], false],
          ['. x . x', [], true],
        ] as const
      ).map(([drawing, clue, expected]) =>
        check(
          `lineDone(line, ${describeRuns(clue)}) for ${drawing}`,
          () => lineDone(lineFrom(drawing), [...clue]),
          String(expected),
          String,
          [{ label: 'line', text: drawing }, key],
        ),
      ),
  },
  {
    name: 'isSolved',
    file: 'step07-isSolved.ts',
    goal: 'Tell whether every row and every column matches its clue.',
    hint: 'clues.rows.every((clue, row) => …) is true when your test is true for every row’s clue, and the row number comes with it. Test lineDone(rowOf(grid, row), clue). Do the same for the columns, and put the two together with &&.',
    tryIt:
      'Solve a picture: it appears in color and the clock stops. The page keeps your best time for each size.',
    checks: ({ isSolved }) => {
      const on = (
        note: string,
        drawing: string,
        clues: Clues,
        expected: boolean,
      ) =>
        check(
          `isSolved(grid, clues), ${note}`,
          () => isSolved(gridFrom(drawing), copyOf(clues)),
          String(expected),
          String,
          [
            ...showGrid(drawing),
            { label: 'clues', text: describeClues(clues) },
          ],
        )
      return [
        on('solved, with crosses', '# # x\nx # x\n# # #', clues3, true),
        on('a square missing', '# # .\n. . .\n# # #', clues3, false),
        on('rows right, columns not', '. # #\n. # .\n# # #', clues3, false),
        on('columns right, rows not', '# # #\n. # .\n# # .', clues3, false),
        on('with another answer that fits', '. #\n# .', diagonal, true),
      ]
    },
  },
  {
    name: 'paintLine',
    file: 'step08-paintLine.ts',
    goal: 'List the cells of a straight line from one cell to another.',
    hint: 'If Math.abs(to.col - from.col) >= Math.abs(to.row - from.row), loop over the columns from Math.min(from.col, to.col) up to Math.max(from.col, to.col), and push { col, row: from.row } for each. If not, do the same with the rows.',
    tryIt:
      'Press on a square and drag along its row or column: every square on the way gets the same mark. Drag from a filled square to clear or cross out a line.',
    checks: ({ paintLine }) => {
      const line = (from: Cell, to: Cell, expected: string) =>
        check(
          `paintLine(${describeCell(from)}, ${describeCell(to)})`,
          () => paintLine({ ...from }, { ...to }),
          expected,
          describeCells,
          [
            {
              label: 'F is from, T is to',
              text: drawCorner((col, row) =>
                col === from.col && row === from.row
                  ? 'F'
                  : col === to.col && row === to.row
                    ? 'T'
                    : '.',
              ),
            },
          ],
        )
      return [
        line(
          { col: 1, row: 1 },
          { col: 3, row: 1 },
          '. . . . .\n. # # # .\n. . . . .\n. . . . .\n. . . . .\n(3 in the list)',
        ),
        line(
          { col: 3, row: 2 },
          { col: 0, row: 2 },
          '. . . . .\n. . . . .\n# # # # .\n. . . . .\n. . . . .\n(4 in the list)',
        ),
        line(
          { col: 2, row: 4 },
          { col: 3, row: 1 },
          '. . . . .\n. . # . .\n. . # . .\n. . # . .\n. . # . .\n(4 in the list)',
        ),
        line(
          { col: 0, row: 0 },
          { col: 4, row: 1 },
          '# # # # #\n. . . . .\n. . . . .\n. . . . .\n. . . . .\n(5 in the list)',
        ),
        check(
          'from after paintLine(from, { col: 4, row: 1 }), where from is { col: 1, row: 1 }',
          () => {
            const from = { col: 1, row: 1 }
            paintLine(from, { col: 4, row: 1 })
            return from
          },
          describeCell({ col: 1, row: 1 }),
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'randomPicture',
    file: 'step09-randomPicture.ts',
    goal: 'Make a grid of random filled and empty squares.',
    hint: 'Array.from({ length: size }, () => …) makes a list of size things, each whatever the arrow function returns. Use it twice, one inside the other. Or use two for loops and push.',
    tryIt:
      'Pick Random: every New game is a puzzle nobody has seen before. Some fit more than one picture, and then any of them counts.',
    checks: ({ randomPicture }) => {
      /** A check with its own random(), giving `values` over and over. */
      const make = (size: number, values: number[], expected: string) => {
        const gives = values.length > 3 ? values : [...values, ...values]
        const about = values.length > 1 ? `${gives.join(', ')}, …` : values[0]
        return check(
          `randomPicture(${size}, random), where random() gives ${about}`,
          () => randomPicture(size, numbers(...values)),
          expected,
          describeGrid,
          [key],
        )
      }
      return [
        make(3, [0], '# # #\n# # #\n# # #'),
        make(2, [0.6], '. .\n. .'),
        make(2, [0.1, 0.7, 0.5, 0.65], '# .\n# .'),
        make(4, [0.2, 0.8, 0.5], '# . # #\n. # # .\n# # . #\n# . # #'),
      ]
    },
  },
]
