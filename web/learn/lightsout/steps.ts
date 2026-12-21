import { boardFrom, draw } from '../../src/games/lightsout/testBoards.ts'
import type { Board, Cell } from '../../src/games/lightsout/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/lightsout/game.ts')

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
    board && [{ label: 'board (row 0 is the top row)', text: draw(board) }],
  )
}

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).sort().join('\n') || 'an empty list'

/** A grid as big as the board with an x on every cell in the list. */
const describePressesOn = (board: Board) => (cells: readonly Cell[]) => {
  const blank = board.map((lights) => lights.map(() => false))
  const count = `${cells.length} ${cells.length === 1 ? 'press' : 'presses'}`
  return `${draw(blank, cells)}\n(${count}, at the x)`
}

/** A `random` that gives these numbers, one after the other, again and again. */
function numbers(...values: number[]): () => number {
  let next = 0
  return () => values[next++ % values.length]
}

const dark = boardFrom(`
  . . .
  . . .
  . . .
`)

const plus = boardFrom(`
  . # .
  # # #
  . # .
`)

const uneven = boardFrom(`
  # . .
  # . #
  . . .
`)

const corner = boardFrom(`
  . . .
  . . .
  . . #
`)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'isLit',
    file: 'step01-isLit.ts',
    goal: 'Find out whether a light is on.',
    hint: 'board[row] is a row, and board[row][col] is a light in it. Mind the order: the row comes first.',
    tryIt:
      'Every light is on now. That is the puzzle until step 7. Pressing does nothing yet: that comes next.',
    checks: ({ isLit }) => {
      const look = (cell: Cell, expected: boolean) =>
        check(
          `isLit(board, ${describeCell(cell)})`,
          () => isLit(uneven, cell),
          String(expected),
          String,
          uneven,
        )
      return [
        look({ col: 0, row: 0 }, true),
        look({ col: 0, row: 1 }, true),
        look({ col: 1, row: 0 }, false),
        look({ col: 2, row: 1 }, true),
      ]
    },
  },
  {
    name: 'flip',
    file: 'step02-flip.ts',
    goal: 'Switch one light on or off.',
    hint: 'board.map((lights, r) => lights.map((lit, c) => …)) makes a new board, light by light. Give back !lit where r is row and c is col, and lit everywhere else. That way, cells off the board need no extra code.',
    tryIt:
      'Press some lights: each press switches the light you press, and only that one. Too easy? The next two steps make it a puzzle.',
    checks: ({ flip }) => {
      const flipOn = (cell: Cell, expected: Board) =>
        check(
          `flip(board, ${describeCell(cell)})`,
          () => flip(plus, cell),
          draw(expected),
          draw,
          plus,
        )
      return [
        flipOn({ col: 0, row: 1 }, boardFrom('. # .\n. # #\n. # .')),
        flipOn({ col: 2, row: 2 }, boardFrom('. # .\n# # #\n. # #')),
        flipOn({ col: -1, row: 0 }, plus),
        flipOn({ col: 1, row: 3 }, plus),
        check(
          'board after flip(board, { col: 1, row: 1 })',
          () => {
            const board = boardFrom(draw(plus))
            flip(board, { col: 1, row: 1 })
            return board
          },
          draw(plus),
          draw,
        ),
      ]
    },
  },
  {
    name: 'neighborsOf',
    file: 'step03-neighborsOf.ts',
    goal: 'List the four cells around a cell.',
    hint: 'The cell on the left is { col: col - 1, row: row }. Return a list with that one and three more like it.',
    tryIt:
      'Move the mouse over the board: the light under it and its neighbors get a ring. Those are the lights a press should switch, but a press still switches only one. You’ll fix that next.',
    checks: ({ neighborsOf }) => [
      check(
        'neighborsOf({ col: 2, row: 1 })',
        () => neighborsOf({ col: 2, row: 1 }),
        describeCells([
          { col: 1, row: 1 },
          { col: 3, row: 1 },
          { col: 2, row: 0 },
          { col: 2, row: 2 },
        ]),
        describeCells,
      ),
      check(
        'neighborsOf({ col: 0, row: 0 })',
        () => neighborsOf({ col: 0, row: 0 }),
        describeCells([
          { col: -1, row: 0 },
          { col: 1, row: 0 },
          { col: 0, row: -1 },
          { col: 0, row: 1 },
        ]),
        describeCells,
      ),
    ],
  },
  {
    name: 'press',
    file: 'step04-press.ts',
    goal: 'Switch a light and its four neighbors.',
    hint: 'Declare next with let, so that each flip can replace it with the new board. A for (const neighbor of neighborsOf(cell)) loop visits the four neighbors.',
    tryIt:
      'Press a light: it switches with its neighbors. This is Lights Out! Press the same light again and it all switches back.',
    checks: ({ press }) => {
      const pressOn = (board: Board, cell: Cell, expected: string) =>
        check(
          `press(board, ${describeCell(cell)})`,
          () => press(board, cell),
          expected,
          draw,
          board,
        )
      return [
        pressOn(dark, { col: 1, row: 1 }, draw(plus)),
        pressOn(dark, { col: 0, row: 0 }, '# # .\n# . .\n. . .'),
        pressOn(plus, { col: 1, row: 1 }, draw(dark)),
        pressOn(uneven, { col: 2, row: 2 }, '# . .\n# . .\n. # #'),
      ]
    },
  },
  {
    name: 'countLit',
    file: 'step05-countLit.ts',
    goal: 'Count the lights that are on.',
    hint: 'Loop over every row, and over every light in it, and add 1 for each light that is true. Or use board.flat(), which puts all the rows together in one long list, and filter that.',
    tryIt: 'The Lights on number at the top counts down as you switch lights off.',
    checks: ({ countLit }) => {
      const all = boardFrom('# # # #\n# # # #\n# # # #\n# # # #')
      return [
        check('countLit(board)', () => countLit(plus), '5', String, plus),
        check('countLit(board)', () => countLit(corner), '1', String, corner),
        check('countLit(board)', () => countLit(dark), '0', String, dark),
        check('countLit(board)', () => countLit(all), '16', String, all),
      ]
    },
  },
  {
    name: 'isSolved',
    file: 'step06-isSolved.ts',
    goal: 'Find out whether every light is off.',
    hint: 'A board is solved when the number of lights that are on is 0. countLit(board) === 0 is true or false, and you can return that.',
    tryIt:
      'Switch every light off: you win, and Best keeps your fewest presses. Too hard? Pick 3 × 3 and press the four corners and the middle.',
    checks: ({ isSolved }) => [
      check('isSolved(board)', () => isSolved(dark), 'true', String, dark),
      check('isSolved(board)', () => isSolved(plus), 'false', String, plus),
      check('isSolved(board)', () => isSolved(corner), 'false', String, corner),
    ],
  },
  {
    name: 'randomPuzzle',
    file: 'step07-randomPuzzle.ts',
    goal: 'Make a new puzzle by pressing random lights on a dark board.',
    hint: 'Math.floor(random() * size) is a random whole number from 0 up to size - 1. A for loop that counts from 0 up to presses repeats the right number of times. Inside it, write board = press(board, { col, row }).',
    tryIt:
      'Press New game: every puzzle is different now, and each one can be solved. Try the other sizes too.',
    checks: ({ randomPuzzle }) => [
      check(
        'randomPuzzle(3, 1, () => 0)',
        () => randomPuzzle(3, 1, () => 0),
        '# # .\n# . .\n. . .',
        draw,
      ),
      check(
        'randomPuzzle(3, 2, random), where random() gives 0.9, 0.1, 0.5 and 0.5',
        () => randomPuzzle(3, 2, numbers(0.9, 0.1, 0.5, 0.5)),
        '. . #\n# # .\n. # .',
        draw,
      ),
      check(
        'randomPuzzle(5, 1, () => 0.99)',
        () => randomPuzzle(5, 1, () => 0.99),
        '. . . . .\n. . . . .\n. . . . .\n. . . . #\n. . . # #',
        draw,
      ),
      check(
        'randomPuzzle(4, 0, () => 0.5)',
        () => randomPuzzle(4, 0, () => 0.5),
        '. . . .\n. . . .\n. . . .\n. . . .',
        draw,
      ),
    ],
  },
  {
    name: 'chaseHint',
    file: 'step08-chaseHint.ts',
    goal: 'List the presses that chase every light down to the bottom row.',
    hint: 'Two for loops, one inside the other: row from 0 while row < board.length - 1, and col from 0 while col < board.length. Use isLit(next, { col, row }) to look, and push the cell below into your list before you press it.',
    tryIt:
      'Press Hint and press the marked lights, in any order: every light moves down to the bottom row. Press Hint again for the top-row trick, and once more to finish.',
    checks: ({ chaseHint }) => {
      const chase = (board: Board, expected: Cell[]) =>
        check(
          'chaseHint(board)',
          () => chaseHint(board),
          describePressesOn(board)(expected),
          describePressesOn(board),
          board,
        )
      const top = boardFrom('# . .\n. . .\n. . .')
      const wide = boardFrom(`
        . . . #
        . # . .
        . . . .
        # . . #
      `)
      return [
        chase(top, [
          { col: 0, row: 1 },
          { col: 0, row: 2 },
          { col: 1, row: 2 },
        ]),
        chase(wide, [
          { col: 3, row: 1 },
          { col: 1, row: 2 },
          { col: 2, row: 2 },
          { col: 3, row: 2 },
          { col: 0, row: 3 },
          { col: 2, row: 3 },
          { col: 3, row: 3 },
        ]),
        chase(corner, []),
        check(
          'board after chaseHint(board)',
          () => {
            chaseHint(top)
            return top
          },
          '# . .\n. . .\n. . .',
          draw,
        ),
      ]
    },
  },
]
