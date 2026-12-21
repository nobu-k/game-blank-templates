import { draw, gridFrom } from '../../src/games/sudoku/grids.ts'
import type { Grid, Marks, Single } from '../../src/games/sudoku/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/sudoku/game.ts')

/** A check that can show what the call is about, such as a grid. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  context?: Check['context'],
): Check {
  return baseCheck(call, run, expected, describe, context)
}

const showGrid = (grid: Grid) => [{ label: 'grid', text: draw(grid) }]

/** Every cell's own number, row by row from the top left. */
const cellNumbers = [
  {
    label: 'the number of each cell',
    text: Array.from({ length: 9 }, (_, row) => {
      const cells = Array.from({ length: 9 }, (_, col) =>
        String(row * 9 + col).padStart(2),
      )
      const line = [cells.slice(0, 3), cells.slice(3, 6), cells.slice(6)]
        .map((box) => box.join(' '))
        .join(' | ')
      return row === 3 || row === 6 ? `---------+----------+---------\n${line}` : line
    }).join('\n'),
  },
]

// The answers, worked out another way than learners do, to draw what to expect.
const rowNumber = (cell: number) => Math.floor(cell / 9)
const colNumber = (cell: number) => cell % 9
const boxNumber = (cell: number) =>
  Math.floor(cell / 27) * 3 + Math.floor((cell % 9) / 3)

const empty: Grid = Array(81).fill(0)

const boxNumbers = [
  { label: 'the box of each cell', text: draw(empty, (_, cell) => String(boxNumber(cell))) },
]

const describeDigits = (digits: readonly number[]) =>
  Array.isArray(digits)
    ? `[${[...digits].sort((a, b) => a - b).join(', ')}]`
    : String(digits)

const describeSingle = (single: Single | null) =>
  single === null ? 'null' : `{ cell: ${single.cell}, digit: ${single.digit} }`

const describeGrid = (grid: Grid | null) =>
  Array.isArray(grid) ? draw(grid) : String(grid)

const digitName = (digit: number) => (digit === 0 ? 'empty' : String(digit))

/** What changed from `before`, one cell per line. */
const describeChanges = (before: Grid) => (after: Grid) => {
  if (!Array.isArray(after)) return String(after)
  if (after.length !== 81) return `a list of ${after.length} numbers instead of 81`
  const changes = after.flatMap((digit, cell) =>
    digit === before[cell]
      ? []
      : [`cell ${cell}: ${digitName(before[cell])} → ${digitName(digit)}`],
  )
  return changes.join('\n') || 'nothing changed'
}

/** The listed cells as #, and `cell` itself as O unless it's listed too. */
const describePeersOf = (cell: number) => (list: readonly number[]) => {
  if (!Array.isArray(list)) return String(list)
  const drawing = draw(empty, (_, other) =>
    list.includes(other) ? '#' : other === cell ? 'O' : '.',
  )
  return `${drawing}\n(${list.length} in the list)`
}

/** The digits of the listed cells, and dots everywhere else. */
const describeCellsOn = (grid: Grid) => (list: readonly number[]) => {
  if (!Array.isArray(list)) return String(list)
  if (list.length === 0) return 'an empty list'
  const drawing = draw(grid, (digit, cell) =>
    list.includes(cell) ? String(digit) : '.',
  )
  return `${drawing}\n(${list.length} in the list)`
}

const puzzle = gridFrom(`
  . 4 . | 7 . 9 | 1 5 .
  . . . | . 8 . | 7 4 .
  . . . | 5 . 4 | 2 . .
  . . . | . 7 2 | 4 . .
  5 8 1 | . 4 . | 9 2 7
  . . 4 | 9 5 . | . . .
  . . 2 | 6 . 3 | . . .
  . 7 8 | . 9 . | . . .
  . 9 3 | 8 . 7 | . 6 .
`)
const solved = gridFrom(`
  2 4 6 | 7 3 9 | 1 5 8
  9 3 5 | 2 8 1 | 7 4 6
  8 1 7 | 5 6 4 | 2 9 3
  3 6 9 | 1 7 2 | 4 8 5
  5 8 1 | 3 4 6 | 9 2 7
  7 2 4 | 9 5 8 | 6 3 1
  4 5 2 | 6 1 3 | 8 7 9
  6 7 8 | 4 9 5 | 3 1 2
  1 9 3 | 8 2 7 | 5 6 4
`)
const without = (grid: Grid, cells: number[]) =>
  grid.map((digit, cell) => (cells.includes(cell) ? 0 : digit))

const rowClash = gridFrom(`
  . 5 . | . . 2 | . 5 .
  . . . | . . . | . . .
  . . 9 | . . . | . . .
  . . . | . . . | . . .
  . . . | . 5 . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
`)
const colClash = gridFrom(`
  . . . | . . . | . . .
  . . . | . 3 . | . . .
  . . . | . . . | . . .
  . . . | . . . | 3 . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . 7 . | . 3 . | . . .
`)
const boxClash = gridFrom(`
  8 . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | 8 . . | . . .
  . . . | . 1 . | . . .
  . . . | . . 8 | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
`)
const threeSevens = gridFrom(`
  7 . . | . . . | . . 7
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  . . . | . . . | . . .
  7 . . | . . . | . . .
`)

/** Solved but for three cells, each with one candidate. */
const almost = without(solved, [12, 50, 77])
/** Four cells that could swap two digits either way, so none has one candidate. */
const stuck = without(solved, [22, 23, 40, 41])
/** 1 and 3 fit in the first empty cell, cell 10, but only 3 leads to a solution. */
const guess = gridFrom(`
  2 4 6 | 7 3 9 | 1 5 8
  9 . 5 | 2 8 . | 7 4 6
  8 . 7 | 5 6 . | . 9 3
  3 6 9 | 1 7 2 | 4 8 5
  5 8 1 | 3 . 6 | 9 2 7
  7 2 4 | 9 5 8 | 6 3 1
  4 5 2 | 6 1 3 | 8 7 9
  6 7 8 | 4 9 . | 3 1 .
  1 . 3 | 8 2 7 | 5 6 4
`)
/** No digit fits in the first empty cell, nor in the other one. */
const noWay = without(solved, [0, 46]).map((digit, cell) => (cell === 1 ? 2 : digit))
const swapped = solved.map((digit, cell) =>
  cell === 0 ? solved[1] : cell === 1 ? solved[0] : digit,
)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'rowOf',
    file: 'step01-rowOf.ts',
    goal: 'Work out which row a cell is in.',
    hint: 'Divide by 9 and round down with Math.floor: 13 / 9 is 1.44…, so cell 13 is in row 1.',
    tryIt:
      'Click a cell, or move around with the arrow keys: its whole row lights up.',
    checks: ({ rowOf }) =>
      [0, 8, 9, 40, 80].map((cell) =>
        check(`rowOf(${cell})`, () => rowOf(cell), String(rowNumber(cell)), String, cellNumbers),
      ),
  },
  {
    name: 'colOf',
    file: 'step02-colOf.ts',
    goal: 'Work out which column a cell is in.',
    hint: 'The % operator gives what is left over after dividing: 13 % 9 is 4, because 13 is one 9 and 4 more.',
    tryIt: 'Click a cell: its column lights up as well as its row.',
    checks: ({ colOf }) =>
      [0, 8, 13, 40, 80].map((cell) =>
        check(`colOf(${cell})`, () => colOf(cell), String(colNumber(cell)), String, cellNumbers),
      ),
  },
  {
    name: 'boxOf',
    file: 'step03-boxOf.ts',
    goal: 'Work out which 3 × 3 box a cell is in.',
    hint: 'Math.floor(rowOf(cell) / 3) is the band of boxes, from 0 at the top to 2 at the bottom. Math.floor(colOf(cell) / 3) is the box within the band, from 0 on the left to 2 on the right.',
    tryIt:
      'Click a cell: its box lights up too. Its digit may appear only once in all that light.',
    checks: ({ boxOf }) =>
      [0, 26, 30, 33, 60].map((cell) =>
        check(`boxOf(${cell})`, () => boxOf(cell), String(boxNumber(cell)), String, [
          ...cellNumbers,
          ...boxNumbers,
        ]),
      ),
  },
  {
    name: 'setValue',
    file: 'step04-setValue.ts',
    goal: 'Write a digit into a copy of the grid.',
    hint: 'const next = [...grid] makes a copy. Change next[cell], then return next.',
    tryIt:
      'Click an empty cell and type a digit, or tap one of the digits under the grid. Backspace, 0 or Erase empties the cell again. The digits of the puzzle stay put.',
    checks: ({ setValue }) => [
      check(
        'setValue(grid, 0, 2)',
        () => setValue(puzzle, 0, 2),
        'cell 0: empty → 2',
        describeChanges(puzzle),
        showGrid(puzzle),
      ),
      check(
        'setValue(grid, 80, 4)',
        () => setValue(puzzle, 80, 4),
        'cell 80: empty → 4',
        describeChanges(puzzle),
        showGrid(puzzle),
      ),
      check(
        'setValue(grid, 1, 0)',
        () => setValue(puzzle, 1, 0),
        'cell 1: 4 → empty',
        describeChanges(puzzle),
        showGrid(puzzle),
      ),
      check(
        'grid after setValue(grid, 2, 6)',
        () => {
          const grid = [...puzzle]
          setValue(grid, 2, 6)
          return grid
        },
        'nothing changed',
        describeChanges(puzzle),
        showGrid(puzzle),
      ),
    ],
  },
  {
    name: 'toggleMark',
    file: 'step05-toggleMark.ts',
    goal: 'Add a pencil mark, or take it out if it’s there already.',
    hint: 'marks.includes(digit) tells you whether it’s there. marks.filter((mark) => mark !== digit) makes a list without it, and [...marks, digit] a list with it added.',
    tryIt:
      'Press Pencil (or N), then type digits into an empty cell: they appear small. Type one again to rub it out. Press Pencil again to write big digits.',
    checks: ({ toggleMark }) => {
      const toggle = (marks: Marks, digit: number, expected: Marks) =>
        check(
          `toggleMark(${describeDigits(marks)}, ${digit})`,
          () => toggleMark(marks, digit),
          describeDigits(expected),
          describeDigits,
        )
      const unchanged = (digit: number) =>
        check(
          `marks after toggleMark(marks, ${digit}), where marks is [1, 8]`,
          () => {
            const marks = [1, 8]
            toggleMark(marks, digit)
            return marks
          },
          '[1, 8]',
          describeDigits,
        )
      return [
        toggle([2, 7], 5, [2, 5, 7]),
        toggle([2, 7], 7, [2]),
        toggle([], 9, [9]),
        unchanged(4),
        unchanged(8),
      ]
    },
  },
  {
    name: 'peers',
    file: 'step06-peers.ts',
    goal: 'List the 20 cells that share a row, a column or a box with a cell.',
    hint: 'Loop over every cell from 0 to 80. Keep the ones that aren’t cell itself and are in the same row, the same column or the same box. || means “or”.',
    tryIt:
      'Press Pencil and mark a 4 in a few empty cells of one row. Then press Pencil again and write a 4 in another cell of that row: the pencilled 4s in its row, column and box disappear.',
    checks: ({ peers }) =>
      [0, 40, 80, 15].map((cell) => {
        const expected = empty
          .map((_, other) => other)
          .filter(
            (other) =>
              other !== cell &&
              (rowNumber(other) === rowNumber(cell) ||
                colNumber(other) === colNumber(cell) ||
                boxNumber(other) === boxNumber(cell)),
          )
        return check(
          `peers(${cell})`,
          () => peers(cell),
          describePeersOf(cell)(expected),
          describePeersOf(cell),
        )
      }),
  },
  {
    name: 'conflicts',
    file: 'step07-conflicts.ts',
    goal: 'Find the cells whose digit is repeated in their row, column or box.',
    hint: 'Loop over the cells and skip the empty ones. peers(cell).some((peer) => grid[peer] === grid[cell]) is true when one of the peers has the same digit.',
    tryIt:
      'Write a digit that’s already in the same row, column or box: both turn red and get a red corner. Erase it and the red goes away.',
    checks: ({ conflicts }) => {
      const find = (grid: Grid, expected: number[]) =>
        check(
          'conflicts(grid)',
          () => conflicts(grid),
          describeCellsOn(grid)(expected),
          describeCellsOn(grid),
          showGrid(grid),
        )
      return [
        find(rowClash, [1, 7]),
        find(colClash, [13, 76]),
        find(boxClash, [30, 50]),
        find(threeSevens, [0, 8, 72]),
        find(puzzle, []),
      ]
    },
  },
  {
    name: 'candidates',
    file: 'step08-candidates.ts',
    goal: 'List the digits that none of a cell’s peers holds.',
    hint: 'peers(cell).map((peer) => grid[peer]) lists the digits around the cell. Keep every digit from 1 to 9 that isn’t in that list: includes and filter help.',
    tryIt:
      'Press Fill marks: every empty cell gets pencil marks for the digits that still fit. A cell with a single mark is a sure thing.',
    checks: ({ candidates }) => {
      const find = (grid: Grid, cell: number, expected: number[]) =>
        check(
          `candidates(grid, ${cell})`,
          () => candidates(grid, cell),
          describeDigits(expected),
          describeDigits,
          showGrid(grid),
        )
      return [
        find(puzzle, 0, [2, 3, 6, 8]),
        find(puzzle, 39, [3]),
        find(puzzle, 9, [1, 2, 3, 6, 9]),
        find(empty, 40, [1, 2, 3, 4, 5, 6, 7, 8, 9]),
      ]
    },
  },
  {
    name: 'singleCandidate',
    file: 'step09-singleCandidate.ts',
    goal: 'Find the first empty cell where only one digit fits.',
    hint: 'In a loop over the cells, skip the ones that aren’t 0. For the others, const digits = candidates(grid, cell), and if digits.length is 1, return { cell, digit: digits[0] }. After the loop, return null.',
    tryIt:
      'Press Hint: it writes a digit where only one fits, and says where. On Easy, you can press it until the grid is full. The game doesn’t notice yet that it’s solved: that’s the next step.',
    checks: ({ singleCandidate }) => {
      const find = (grid: Grid, expected: Single | null) =>
        check(
          'singleCandidate(grid)',
          () => singleCandidate(grid),
          describeSingle(expected),
          describeSingle,
          showGrid(grid),
        )
      return [
        find(almost, { cell: 12, digit: 2 }),
        find(puzzle, { cell: 2, digit: 6 }),
        find(stuck, null),
        find(empty, null),
      ]
    },
  },
  {
    name: 'isSolved',
    file: 'step10-isSolved.ts',
    goal: 'Tell whether the grid is full and nothing clashes.',
    hint: 'grid.includes(0) tells you whether a cell is still empty, and conflicts(grid).length how many digits clash. ! turns true into false and back.',
    tryIt:
      'Finish a puzzle: the clock stops and the game says Solved! On Easy, Hint can finish it for you, but only a puzzle solved without hints counts for Best.',
    checks: ({ isSolved }) => {
      const on = (grid: Grid, note: string, expected: boolean) =>
        check(
          `isSolved(grid), ${note}`,
          () => isSolved(grid),
          String(expected),
          String,
          showGrid(grid),
        )
      return [
        on(solved, 'a solved grid', true),
        on(without(solved, [40]), 'one empty cell', false),
        on(swapped, 'full, with two digits swapped', false),
        on(empty, 'an empty grid', false),
      ]
    },
  },
  {
    name: 'solve',
    file: 'step11-solve.ts',
    goal: 'Fill in the whole grid by trying digits and backtracking.',
    hint: 'for (const digit of candidates(grid, cell)) { … } loops over the digits that fit. If you see “Maximum call stack size exceeded”, the function never stops calling itself: check point 2.',
    tryIt:
      'Press Give up: your solver fills in the rest of the puzzle in a flash, even on Hard.',
    checks: ({ solve }) => {
      const fewGaps = without(solved, [0, 40, 80])
      const on = (grid: Grid, note: string, expected: Grid | null) =>
        check(
          `solve(grid), ${note}`,
          () => solve(grid),
          describeGrid(expected),
          describeGrid,
          showGrid(grid),
        )
      return [
        on(fewGaps, 'three empty cells', solved),
        on(guess, 'where the first guess is wrong', solved),
        on(solved, 'already full', solved),
        on(noWay, 'where nothing fits in the top left cell', null),
        check(
          'grid after solve(grid)',
          () => {
            const grid = [...fewGaps]
            solve(grid)
            return grid
          },
          describeGrid(fewGaps),
          describeGrid,
          showGrid(fewGaps),
        ),
      ]
    },
  },
]
