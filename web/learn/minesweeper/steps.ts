import { randomFrom } from '../../src/games/minesweeper/random.ts'
import {
  boardFrom,
  draw,
  drawCells,
  KEY,
} from '../../src/games/minesweeper/testBoards.ts'
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/minesweeper/game.ts')

/** A check that can show the board it's about. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
): Check {
  return baseCheck(
    call,
    run,
    expected,
    describe,
    board && [
      { label: 'board (row 0 is the top row)', text: draw(board) },
      { label: 'key', text: KEY },
    ],
  )
}

/** A check of a function that returns a new board. */
function boardCheck(
  call: string,
  run: () => Board,
  expected: string,
  board: Board,
): Check {
  return check(call, run, expected, draw, board)
}

/** A check that the board given to a function is the same afterwards. */
function unchangedCheck(
  call: string,
  change: (board: Board) => void,
  drawing: string,
): Check {
  return check(
    `board after ${call}`,
    () => {
      const board = boardFrom(drawing)
      change(board)
      return board
    },
    draw(boardFrom(drawing)),
    draw,
    boardFrom(drawing),
  )
}

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).sort().join('\n') || 'an empty list'

const isOnBoard = ({ col, row }: Cell, size: number) =>
  Number.isInteger(col) &&
  Number.isInteger(row) &&
  col >= 0 &&
  row >= 0 &&
  col < size &&
  row < size

/** What is right and wrong about a list of mines. */
const describeMines =
  (size: number, safeCell: Cell) => (mines: readonly Cell[]) => {
    const amount = (count: number) => (count === 0 ? 'none' : String(count))
    const taken = mines.length - new Set(mines.map(describeCell)).size
    const off = mines.filter((mine) => !isOnBoard(mine, size)).length
    const near = mines.filter(
      ({ col, row }) =>
        Math.abs(col - safeCell.col) <= 1 && Math.abs(row - safeCell.row) <= 1,
    ).length
    return [
      `${mines.length} mines`,
      `${amount(taken)} on a square that already has one`,
      `${amount(off)} off the board`,
      `${amount(near)} on or next to ${describeCell(safeCell)}`,
    ].join('\n')
  }

/** How `describeMines` describes a list without mistakes. */
const allFine = (count: number, safeCell: Cell) =>
  [
    `${count} mines`,
    'none on a square that already has one',
    'none off the board',
    `none on or next to ${describeCell(safeCell)}`,
  ].join('\n')

const sameCells = (a: readonly Cell[], b: readonly Cell[]) =>
  describeCells(a) === describeCells(b)

const plain = `
  . . .
  . f .
  . . .
`

const scattered = boardFrom(`
  * . . .
  . . * .
  * . . *
  . . . .
`)

const field = `
  . . . . .
  . . . . .
  . . . * .
  . . . . .
  * . . . .
`

const flagging = `
  * . .
  . 1 .
  . . f
`

const lost = `
  * 1 . .
  1 1 f .
  . . . F
  X . * .
`

const chordable = boardFrom(`
  . . . .
  . 1 . .
  . . F .
  . . . .
`)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'reveal',
    file: 'step01-reveal.ts',
    goal: 'Reveal the square that was clicked.',
    hint: 'board.map((squares, row) => squares.map((square, col) => …)) visits every square, and tells you its column and row. For the square at cell, return { ...square, isRevealed: true }: a copy of it with one thing changed. Return every other square as it is.',
    tryIt:
      'Click some squares: they open. They are all empty, because there are no mines yet.',
    checks: ({ reveal }) => {
      const board = boardFrom(plain)
      const at = (cell: Cell, expected: string) =>
        boardCheck(
          `reveal(board, ${describeCell(cell)})`,
          () => reveal(board, cell),
          expected,
          board,
        )
      return [
        at({ col: 1, row: 0 }, '. 0 .\n. f .\n. . .'),
        at({ col: 2, row: 2 }, '. . .\n. f .\n. . 0'),
        at({ col: 1, row: 1 }, '. . .\n. f .\n. . .'),
        unchangedCheck(
          'reveal(board, { col: 0, row: 0 })',
          (each) => reveal(each, { col: 0, row: 0 }),
          plain,
        ),
      ]
    },
  },
  {
    name: 'neighborsOf',
    file: 'step02-neighborsOf.ts',
    goal: 'List the up to eight squares around a square.',
    hint: 'Two for loops, one inside the other: rows from row - 1 to row + 1, and columns from col - 1 to col + 1. Skip the cell itself, and every cell with a column or row below 0, or not below size.',
    tryIt:
      'Reveal some squares: each shows how many neighbors it has, 8 in the middle, 5 along an edge and 3 in a corner. Point at one to see its covered neighbors light up.',
    checks: ({ neighborsOf }) => {
      const around = (cell: Cell, size: number, expected: Cell[]) =>
        check(
          `neighborsOf(${describeCell(cell)}, ${size})`,
          () => neighborsOf(cell, size),
          describeCells(expected),
          describeCells,
        )
      return [
        around({ col: 4, row: 2 }, 9, [
          { col: 3, row: 1 },
          { col: 4, row: 1 },
          { col: 5, row: 1 },
          { col: 3, row: 2 },
          { col: 5, row: 2 },
          { col: 3, row: 3 },
          { col: 4, row: 3 },
          { col: 5, row: 3 },
        ]),
        around({ col: 0, row: 0 }, 9, [
          { col: 1, row: 0 },
          { col: 0, row: 1 },
          { col: 1, row: 1 },
        ]),
        around({ col: 8, row: 5 }, 9, [
          { col: 7, row: 4 },
          { col: 8, row: 4 },
          { col: 7, row: 5 },
          { col: 7, row: 6 },
          { col: 8, row: 6 },
        ]),
        around({ col: 15, row: 15 }, 16, [
          { col: 14, row: 14 },
          { col: 15, row: 14 },
          { col: 14, row: 15 },
        ]),
      ]
    },
  },
  {
    name: 'placeMines',
    file: 'step03-placeMines.ts',
    goal: 'Pick random squares for the mines, away from the first click.',
    hint: 'Math.floor(random() * free.length) is a random position in the list free. free[index] is the cell at that position, and free.splice(index, 1) takes it out of the list.',
    tryIt:
      'Mines hide under the squares now. The first square you reveal is always safe; keep going and you will hit one. The numbers still count neighbors, not mines. That’s next.',
    checks: ({ placeMines }) => {
      const center = { col: 4, row: 4 }
      const corner = { col: 15, row: 0 }
      const twice = (first: number, second: number) => [
        placeMines(9, 10, center, randomFrom(first)),
        placeMines(9, 10, center, randomFrom(second)),
      ]
      return [
        check(
          'placeMines(9, 10, { col: 4, row: 4 }, random)',
          () => placeMines(9, 10, center, randomFrom(1)),
          allFine(10, center),
          describeMines(9, center),
        ),
        check(
          'placeMines(16, 40, { col: 15, row: 0 }, random)',
          () => placeMines(16, 40, corner, randomFrom(2)),
          allFine(40, corner),
          describeMines(16, corner),
        ),
        check(
          'placeMines(3, 5, { col: 0, row: 0 }, random)',
          () => placeMines(3, 5, { col: 0, row: 0 }, randomFrom(3)),
          '. . *\n. . *\n* * *\n(5 in the list)',
          (mines) => `${drawCells(3, mines)}\n(${mines.length} in the list)`,
        ),
        check(
          'placeMines(9, 10, …) twice, with the same random numbers',
          () => twice(4, 4),
          'the same mines',
          ([a, b]) => (sameCells(a, b) ? 'the same mines' : 'different mines'),
        ),
        check(
          'placeMines(9, 10, …) twice, with other random numbers',
          () => twice(5, 6),
          'different mines',
          ([a, b]) => (sameCells(a, b) ? 'the same mines' : 'different mines'),
        ),
      ]
    },
  },
  {
    name: 'countMinesAround',
    file: 'step04-countMinesAround.ts',
    goal: 'Count the mines around a square.',
    hint: 'Filter the neighbors: keep the ones for which board[neighbor.row][neighbor.col].isMine is true. The length of what is left is the answer.',
    tryIt:
      'The numbers count mines now: a 2 has two mines among its neighbors. Reveal some squares and work out where a mine has to be.',
    checks: ({ countMinesAround }) => {
      const count = (cell: Cell, expected: number) =>
        check(
          `countMinesAround(board, ${describeCell(cell)})`,
          () => countMinesAround(scattered, cell),
          String(expected),
          String,
          scattered,
        )
      return [
        count({ col: 1, row: 1 }, 3),
        count({ col: 3, row: 3 }, 1),
        count({ col: 0, row: 0 }, 0),
        count({ col: 1, row: 3 }, 1),
      ]
    },
  },
  {
    name: 'revealArea',
    file: 'step05-revealArea.ts',
    goal: 'Open everything around a square that has no mines around it.',
    hint: 'In the loop, revealArea calls itself with the board so far: next = revealArea(next, neighbor). Every call reveals more, and a call on a square that is revealed already gives the board back at once. That is what makes it stop.',
    tryIt:
      'Reveal a square without a number: the whole area around it opens, up to the numbers at its edge. This is Minesweeper!',
    checks: ({ revealArea }) => {
      const board = boardFrom(field)
      const flagged = boardFrom(field.replace('. . . . .', '. . . . f'))
      const at = (on: Board, cell: Cell, expected: string) =>
        boardCheck(
          `revealArea(board, ${describeCell(cell)})`,
          () => revealArea(on, cell),
          expected,
          on,
        )
      return [
        at(
          board,
          { col: 0, row: 0 },
          '0 0 0 0 0\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . .',
        ),
        at(
          board,
          { col: 4, row: 4 },
          '. . . . .\n. . . . .\n. . . * .\n. 1 1 1 1\n* 1 0 0 0',
        ),
        at(
          board,
          { col: 2, row: 1 },
          '. . . . .\n. . 1 . .\n. . . * .\n. . . . .\n* . . . .',
        ),
        at(
          flagged,
          { col: 0, row: 0 },
          '0 0 0 0 f\n0 0 1 1 1\n0 0 1 * .\n1 1 1 . .\n* . . . .',
        ),
        at(
          board,
          { col: 0, row: 4 },
          '. . . . .\n. . . . .\n. . . * .\n. . . . .\nX . . . .',
        ),
      ]
    },
  },
  {
    name: 'toggleFlag',
    file: 'step06-toggleFlag.ts',
    goal: 'Put a flag on a covered square, or take it away.',
    hint: 'It works like reveal in step 1, with { ...square, isFlagged: !square.isFlagged } as the new square. The ! turns true into false and false into true.',
    tryIt:
      'Right-click a covered square to flag it. On a phone, hold it, or switch to Flag. A flagged square won’t open by accident; right-click again to take the flag away.',
    checks: ({ toggleFlag }) => {
      const board = boardFrom(flagging)
      const at = (cell: Cell, expected: string) =>
        boardCheck(
          `toggleFlag(board, ${describeCell(cell)})`,
          () => toggleFlag(board, cell),
          expected,
          board,
        )
      return [
        at({ col: 0, row: 0 }, 'F . .\n. 1 .\n. . f'),
        at({ col: 2, row: 2 }, '* . .\n. 1 .\n. . .'),
        at({ col: 1, row: 1 }, '* . .\n. 1 .\n. . f'),
        unchangedCheck(
          'toggleFlag(board, { col: 1, row: 0 })',
          (each) => toggleFlag(each, { col: 1, row: 0 }),
          flagging,
        ),
      ]
    },
  },
  {
    name: 'minesLeft',
    file: 'step07-minesLeft.ts',
    goal: 'Count down the mines as you flag them.',
    hint: 'board.flat() puts all the rows together in one long list. Count the squares in it that have isFlagged, and subtract that from mineCount.',
    tryIt:
      'The Mines number at the top goes down with every flag. Plant too many and it goes below 0.',
    checks: ({ minesLeft }) => {
      const on = (drawing: string, expected: number) => {
        const board = boardFrom(drawing)
        return check(
          'minesLeft(board, 3)',
          () => minesLeft(board, 3),
          String(expected),
          String,
          board,
        )
      }
      return [
        on('F . . .\n. . * .\n. f . .\n. . . *', 1),
        on('* . . .\n. . * .\n. . . .\n. . . *', 3),
        on('F f . .\n. . F .\n. f . .\n. . . *', -1),
      ]
    },
  },
  {
    name: 'isWon',
    file: 'step08-isWon.ts',
    goal: 'Find out whether the game is won.',
    hint: 'board.flat().every(…) is true when your test is true for every square. Or loop over every row and square, and return false as soon as you find a square without a mine that isn’t revealed.',
    tryIt:
      'Reveal every safe square to win. The timer stops, the mines get their flags and the page keeps your best time for each level.',
    checks: ({ isWon }) => {
      const on = (drawing: string, expected: boolean) => {
        const board = boardFrom(drawing)
        return check(
          'isWon(board)',
          () => isWon(board),
          String(expected),
          String,
          board,
        )
      }
      return [
        on('* 1 0\n1 1 0\n0 0 0', true),
        on('* 1 0\n1 1 0\n0 0 .', false),
        on('F 1 0\n1 1 0\n0 0 0', true),
        on('* 1 0\n1 1 0\n0 0 f', false),
      ]
    },
  },
  {
    name: 'revealMines',
    file: 'step09-revealMines.ts',
    goal: 'Show where all the mines were.',
    hint: 'Two maps again, as in step 1. This time the test is about the square itself: does it have a mine, and no flag?',
    tryIt:
      'Reveal a mine on purpose: now all the mines show. A crossed-out flag was a wrong guess.',
    checks: ({ revealMines }) => {
      const board = boardFrom(lost)
      const allFlagged = boardFrom('F 1\n1 1')
      return [
        boardCheck(
          'revealMines(board)',
          () => revealMines(board),
          'X 1 . .\n1 1 f .\n. . . F\nX . X .',
          board,
        ),
        boardCheck(
          'revealMines(board)',
          () => revealMines(allFlagged),
          'F 1\n1 1',
          allFlagged,
        ),
        unchangedCheck('revealMines(board)', (each) => revealMines(each), lost),
      ]
    },
  },
  {
    name: 'chord',
    file: 'step10-chord.ts',
    goal: 'Reveal the other neighbors of a number once its mines are flagged.',
    hint: 'Count the flags among neighborsOf(cell, board.length). If the square is revealed and that count is the same as countMinesAround(board, cell), call revealArea on each neighbor, the way revealArea itself does in step 5.',
    tryIt:
      'Flag the mines around a number, then click the number: its other neighbors open at once. Was a flag wrong? Then it costs you the game.',
    checks: ({ chord }) => {
      const unflagged = boardFrom('. . . .\n. 1 . .\n. . * .\n. . . .')
      const wrong = boardFrom('f . . .\n. 1 . .\n. . * .\n. . . .')
      const at = (board: Board, cell: Cell, expected: string) =>
        boardCheck(
          `chord(board, ${describeCell(cell)})`,
          () => chord(board, cell),
          expected,
          board,
        )
      return [
        at(chordable, { col: 1, row: 1 }, '0 0 0 0\n0 1 1 1\n0 1 F .\n0 1 . .'),
        at(unflagged, { col: 1, row: 1 }, '. . . .\n. 1 . .\n. . * .\n. . . .'),
        at(wrong, { col: 1, row: 1 }, 'f 0 0 0\n0 1 1 1\n0 1 X .\n0 1 . .'),
        at(chordable, { col: 3, row: 3 }, '. . . .\n. 1 . .\n. . F .\n. . . .'),
      ]
    },
  },
]
