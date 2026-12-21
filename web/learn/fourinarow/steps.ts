import { boardFrom, draw } from '../../src/games/fourinarow/testBoards.ts'
import type {
  Board,
  Cell,
  Direction,
  Disc,
} from '../../src/games/fourinarow/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/fourinarow/game.ts')

/** A board with column numbers across the top and row numbers down the side. */
function drawBoard(board: Board): string {
  const plain = draw(board)
  if (!Array.isArray(board)) return plain
  const rows = plain.split('\n').map((line, row) => `${row}  ${line}`)
  return ['   0 1 2 3 4 5 6', ...rows].join('\n')
}

/** Red begins, so it's red's turn whenever both have played equally often. */
function turnOf(board: Board): Disc {
  const count = (disc: Disc) =>
    board.flat().filter((each) => each === disc).length
  return count('red') === count('yellow') ? 'red' : 'yellow'
}

/** A check that can show the board it's about, and whose turn it is there. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
  showTurn = false,
): Check {
  const context = board && [{ label: 'board', text: drawBoard(board) }]
  if (context && showTurn) {
    context.push({ label: 'whose turn', text: `'${turnOf(board)}'` })
  }
  return baseCheck(call, run, expected, describe, context)
}

/** Discs in quotes, as they are written in the code. */
const describeDisc = (disc: unknown) =>
  typeof disc === 'string' ? `'${disc}'` : String(disc)

const describeCell = (cell: Cell) =>
  typeof cell === 'object' && cell !== null
    ? `{ col: ${cell.col}, row: ${cell.row} }`
    : String(cell)

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  Array.isArray(cells)
    ? cells.map(describeCell).sort().join('\n') || 'an empty list'
    : String(cells)

const describeWin = (win: unknown) => {
  if (typeof win !== 'object' || win === null) return String(win)
  const { disc, cells } = win as { disc?: unknown; cells?: Cell[] }
  return `disc: ${describeDisc(disc)}\ncells:\n${describeCells(cells ?? [])}`
}

const describeColumns = (columns: readonly number[]) =>
  Array.isArray(columns) ? `[${columns.join(', ')}]` : String(columns)

const empty = boardFrom('')

/** Column 0 is full, and column 6 has room for one more. */
const stacked = boardFrom(`
  Y . . . . . .
  R . . . . . R
  Y . . . . . Y
  R . . . . . R
  Y . Y . . . Y
  R . R Y . . R
`)

const lines = boardFrom(`
  . . . R . . .
  . . R Y . . Y
  . R Y Y . . Y
  R R R R Y . Y
`)

const across = boardFrom(`
  . Y Y Y . . .
  . R R R R . .
`)

const column = boardFrom(`
  . . . . Y . .
  . . . . Y . .
  . . . R Y . .
  . R R R Y . .
`)

const diagonal = boardFrom(`
  . . . . Y . .
  . . . Y R . .
  . . Y R R . .
  R Y R Y R . Y
`)

const threes = boardFrom(`
  . . R . . . .
  . . Y Y Y . .
  . R R R Y . .
`)

/** Red can win in column 3, where the disc falls to the bottom. */
const landing = boardFrom(`
  . . . . Y Y Y
  . . . . R R R
`)

/** No four in a row anywhere. */
const full = boardFrom(`
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
`)

/** Red to play. A red disc in column 6 makes four across. */
const redCanWin = boardFrom(`
  . Y Y R Y Y .
  . R Y R R R .
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
`)

/** Yellow to play, and yellow had better take column 6. */
const yellowMustBlock = boardFrom(`
  . Y Y R Y Y .
  R R Y R R R .
  Y Y R R Y Y R
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
`)

/** Yellow to play, and only column 6 has room: right under red's win. */
const yellowIsStuck = boardFrom(`
  Y Y R R Y Y .
  R R Y R R R .
  Y Y R R Y Y .
  R R Y Y R R Y
  Y Y R R Y Y R
  R R Y Y R R Y
`)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'lowestEmptyRow',
    file: 'step01-lowestEmptyRow.ts',
    goal: 'Find the row where a dropped disc lands.',
    hint: 'Count down: for (let row = 5; row >= 0; row--) starts at the bottom row. The first row where board[row][col] is null is the answer. After the loop, return -1.',
    tryIt:
      'Move the mouse over a column: a faint disc shows at the bottom, where it would land. Clicking does nothing yet.',
    checks: ({ lowestEmptyRow }) => {
      const find = (board: Board, col: number, expected: number) =>
        check(
          `lowestEmptyRow(board, ${col})`,
          () => lowestEmptyRow(board, col),
          String(expected),
          String,
          board,
        )
      return [
        find(empty, 3, 5),
        find(stacked, 2, 3),
        find(stacked, 0, -1),
        find(stacked, 6, 0),
      ]
    },
  },
  {
    name: 'dropDisc',
    file: 'step02-dropDisc.ts',
    goal: 'Drop a disc into a column.',
    hint: 'board.map((row) => [...row]) copies every row, so you can change the copy without touching board. Then put the disc into copy[row][col], where row comes from lowestEmptyRow.',
    tryIt:
      'Click a column, tap it or press a key from 1 to 7: a disc drops in and lands on top of the others. They’re all red for now.',
    checks: ({ dropDisc }) => [
      check(
        "dropDisc(board, 3, 'red')",
        () => dropDisc(empty, 3, 'red'),
        drawBoard(boardFrom('. . . R . . .')),
        drawBoard,
        empty,
      ),
      check(
        "dropDisc(board, 2, 'red')",
        () => dropDisc(stacked, 2, 'red'),
        drawBoard(
          boardFrom(`
            Y . . . . . .
            R . . . . . R
            Y . . . . . Y
            R . R . . . R
            Y . Y . . . Y
            R . R Y . . R
          `),
        ),
        drawBoard,
        stacked,
      ),
      check(
        "dropDisc(board, 0, 'yellow'), where column 0 is full",
        () => dropDisc(stacked, 0, 'yellow'),
        drawBoard(stacked),
        drawBoard,
        stacked,
      ),
      check(
        "board after dropDisc(board, 6, 'yellow')",
        () => {
          const board = stacked.map((row) => [...row])
          dropDisc(board, 6, 'yellow')
          return board
        },
        drawBoard(stacked),
        drawBoard,
        stacked,
      ),
    ],
  },
  {
    name: 'nextDisc',
    file: 'step03-nextDisc.ts',
    goal: 'Find out whose turn it is.',
    hint: 'board.flat() puts all the rows together in one long list. Then filter((disc) => disc === \'red\') keeps just the red discs, and its length is how many there are.',
    tryIt:
      'Red and yellow take turns now. Choose 2 players and play both sides. With 1 player, the computer can’t find a free column yet.',
    checks: ({ nextDisc }) => {
      const cases: [Board, Disc][] = [
        [empty, 'red'],
        [boardFrom('. . . R . . .'), 'yellow'],
        [stacked, 'red'],
        [yellowMustBlock, 'yellow'],
      ]
      return cases.map(([board, expected]) =>
        check(
          'nextDisc(board)',
          () => nextDisc(board),
          describeDisc(expected),
          describeDisc,
          board,
        ),
      )
    },
  },
  {
    name: 'validColumns',
    file: 'step04-validColumns.ts',
    goal: 'List the columns that still have room.',
    hint: 'A column has room as long as its top space, board[0][col], is null. Loop over the columns from 0 to 6 and push those into a list.',
    tryIt:
      'Choose 1 player and Easy: the computer answers each of your discs with a yellow one, in a random column. Nobody wins yet, not even with four in a row.',
    checks: ({ validColumns }) => {
      const cases: [Board, string][] = [
        [empty, '[0, 1, 2, 3, 4, 5, 6]'],
        [stacked, '[1, 2, 3, 4, 5, 6]'],
        [redCanWin, '[0, 6]'],
        [full, '[]'],
      ]
      return cases.map(([board, expected]) =>
        check(
          'validColumns(board)',
          () => validColumns(board),
          expected,
          describeColumns,
          board,
        ),
      )
    },
  },
  {
    name: 'lineOfFour',
    file: 'step05-lineOfFour.ts',
    goal: 'Tell whether four cells in a line hold the same disc.',
    hint: 'The cell `step` steps away is { col: start.col + step * direction.col, row: start.row + step * direction.row }. Read a cell with board[row]?.[col]: the ?. gives undefined instead of crashing when the row is off the board.',
    tryIt:
      'Get four in a row: they light up. The game still goes on, though.',
    checks: ({ lineOfFour }) => {
      const walk = (start: Cell, direction: Direction, expected: Cell[]) =>
        check(
          `lineOfFour(board, ${describeCell(start)}, ${describeCell(direction)})`,
          () => lineOfFour(lines, start, direction),
          describeCells(expected),
          describeCells,
          lines,
        )
      return [
        walk({ col: 0, row: 5 }, { col: 1, row: 0 }, [
          { col: 0, row: 5 },
          { col: 1, row: 5 },
          { col: 2, row: 5 },
          { col: 3, row: 5 },
        ]),
        walk({ col: 1, row: 5 }, { col: 1, row: 0 }, []),
        walk({ col: 0, row: 5 }, { col: 1, row: -1 }, [
          { col: 0, row: 5 },
          { col: 1, row: 4 },
          { col: 2, row: 3 },
          { col: 3, row: 2 },
        ]),
        walk({ col: 5, row: 0 }, { col: 0, row: 1 }, []),
        walk({ col: 6, row: 3 }, { col: 0, row: 1 }, []),
      ]
    },
  },
  {
    name: 'winner',
    file: 'step06-winner.ts',
    goal: 'Find who has four in a row, and where.',
    hint: 'Loop over the rows, and inside that over the columns. For each cell, const disc = board[row][col]. If disc isn\'t null, loop over the directions with for (const direction of DIRECTIONS). As soon as lineOfFour gives four cells, return { disc, cells }.',
    tryIt:
      'Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.',
    checks: ({ winner }) => {
      const cases: [Board, string][] = [
        [
          across,
          describeWin({
            disc: 'red',
            cells: [1, 2, 3, 4].map((col) => ({ col, row: 5 })),
          }),
        ],
        [
          column,
          describeWin({
            disc: 'yellow',
            cells: [2, 3, 4, 5].map((row) => ({ col: 4, row })),
          }),
        ],
        [
          diagonal,
          describeWin({
            disc: 'yellow',
            cells: [1, 2, 3, 4].map((col) => ({ col, row: 6 - col })),
          }),
        ],
        [threes, 'null'],
        [full, 'null'],
      ]
      return cases.map(([board, expected]) =>
        check(
          'winner(board)',
          () => winner(board),
          expected,
          describeWin,
          board,
        ),
      )
    },
  },
  {
    name: 'isFull',
    file: 'step07-isFull.ts',
    goal: 'Tell whether every space has a disc.',
    hint: 'You already have a function that lists the columns with room. How long is that list when the board is full?',
    tryIt:
      'Fill the board without four in a row: the game ends in a draw, and Draws counts it. One way: choose 2 players and press 1 3 2 4 5 7 6, six times over.',
    checks: ({ isFull }) => {
      const cases: [Board, boolean][] = [
        [empty, false],
        [stacked, false],
        [yellowIsStuck, false],
        [full, true],
      ]
      return cases.map(([board, expected]) =>
        check(
          'isFull(board)',
          () => isFull(board),
          String(expected),
          String,
          board,
        ),
      )
    },
  },
  {
    name: 'winningColumn',
    file: 'step08-winningColumn.ts',
    goal: 'Find a column that wins at once.',
    hint: 'for (const col of validColumns(board)) loops over the columns with room. dropDisc(board, col, disc) makes the board after that move, and winner tells you whether it has four in a row of disc.',
    tryIt:
      'Choose 1 player and Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.',
    checks: ({ winningColumn }) => {
      const find = (board: Board, disc: Disc, expected: number) =>
        check(
          `winningColumn(board, ${describeDisc(disc)})`,
          () => winningColumn(board, disc),
          String(expected),
          String,
          board,
        )
      return [
        find(threes, 'red', 0),
        find(threes, 'yellow', 1),
        find(landing, 'red', 3),
        find(landing, 'yellow', -1),
        find(empty, 'red', -1),
      ]
    },
  },
  {
    name: 'minimax',
    file: 'step09-minimax.ts',
    goal: 'Look a few discs ahead, as if both players play their best.',
    hint: 'Use map on validColumns(board) to turn each column into a result. Math.max(...results) and Math.min(...results) give the highest and the lowest. If the page hangs or you see “Maximum call stack size exceeded”, check points 1 and 2, and that you pass depth - 1.',
    tryIt:
      'Choose Hard and try to beat it. It never leaves you a winning spot right above its disc, and it sets traps of its own.',
    checks: ({ minimax }) => {
      const value = (
        board: Board,
        disc: Disc,
        depth: number,
        expected: number,
      ) =>
        check(
          `minimax(board, ${describeDisc(disc)}, ${depth})`,
          () => minimax(board, disc, depth),
          String(expected),
          String,
          board,
          board !== full,
        )
      return [
        value(redCanWin, 'red', 1, 1),
        value(yellowMustBlock, 'red', 2, 0),
        value(yellowIsStuck, 'yellow', 1, 0),
        value(yellowIsStuck, 'yellow', 2, -1),
        value(full, 'red', 4, 0),
      ]
    },
  },
]
