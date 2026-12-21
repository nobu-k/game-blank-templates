import {
  boardFrom,
  draw,
  drawWithNumbers,
} from '../../src/games/pegsolitaire/testBoards.ts'
import type { Board, Cell } from '../../src/games/pegsolitaire/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/pegsolitaire/game.ts')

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
      {
        label: 'board (o is a peg, . an empty hole)',
        text: drawWithNumbers(board),
      },
    ],
  )
}

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).sort().join('\n') || 'an empty list'

const quote = (text: string) => JSON.stringify(text)

// Each check gets its own copy of a board, so one that a step changed by
// mistake can't spoil the checks after it.
const START = `
      o o o
      o o o
  o o o o o o o
  o o o . o o o
  o o o o o o o
      o o o
      o o o
`

const MIDDLE = `
      o . o
      o . o
  o o o o . o o
  o . o o o . o
  o o . o o o o
      o o .
      . o o
`

const AFTER_ONE = `
      o o o
      o . o
  o o o . o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
`

const AFTER_TWO = `
      o o o
      o . o
  o . . o o o o
  o o o o o o o
  o o o o o o o
      o o o
      o o o
`

const ONE_PEG = `
      . . .
      . . .
  . . . . . . .
  . . . . . . .
  . . . . . . o
      . . .
      . . .
`

const start = () => boardFrom(START)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'isOnBoard',
    file: 'step01-isOnBoard.ts',
    goal: 'Give the board its cross shape.',
    hint: 'Make two more true-or-false values like isInSquare: one for the middle columns (col >= 2 && col <= 4) and one for the middle rows. Then put the three together with && and ||. Parentheses make sure the || goes first.',
    tryIt:
      'The board is a cross of 33 holes now. They all look empty: the pegs come next.',
    checks: ({ isOnBoard }) => {
      const on = (cell: Cell, expected: boolean) =>
        check(
          `isOnBoard(${describeCell(cell)})`,
          () => isOnBoard(cell),
          String(expected),
        )
      return [
        on({ col: 3, row: 3 }, true),
        on({ col: 6, row: 4 }, true),
        on({ col: 1, row: 1 }, false),
        on({ col: 5, row: 6 }, false),
        on({ col: -1, row: 3 }, false),
      ]
    },
  },
  {
    name: 'pegAt',
    file: 'step02-pegAt.ts',
    goal: 'Find out whether a hole has a peg in it.',
    hint: 'board[row][col] is a hole: the row comes first. If the row doesn’t exist, board[row] is undefined, and reading from that crashes. board[row]?.[col] gives undefined instead. Compare it with === true to turn that into false.',
    tryIt:
      'The pegs are in! Pick one, then the empty hole: the peg moves there, from anywhere. The real rules come over the next steps.',
    checks: ({ pegAt }) => {
      const look = (cell: Cell, expected: boolean) => {
        const board = start()
        return check(
          `pegAt(board, ${describeCell(cell)})`,
          () => pegAt(board, cell),
          String(expected),
          String,
          board,
        )
      }
      return [
        look({ col: 3, row: 2 }, true),
        look({ col: 0, row: 4 }, true),
        look({ col: 3, row: 3 }, false),
        look({ col: 0, row: 0 }, false),
        look({ col: 3, row: 9 }, false),
      ]
    },
  },
  {
    name: 'middleOf',
    file: 'step03-middleOf.ts',
    goal: 'Find the hole between the start and the end of a jump.',
    hint: 'Halfway between two numbers is their sum divided by 2. Do that once for the columns and once for the rows, and return a new { col, row } object.',
    tryIt:
      'Pick a peg, then point the mouse at the empty hole two holes away, or drag the peg there: the peg in between gets a cross. That’s the peg a jump takes. But the peg still moves anywhere and takes nothing: the rules come next.',
    checks: ({ middleOf }) =>
      [
        [{ col: 3, row: 1 }, { col: 3, row: 3 }, { col: 3, row: 2 }],
        [{ col: 5, row: 3 }, { col: 3, row: 3 }, { col: 4, row: 3 }],
        [{ col: 2, row: 4 }, { col: 4, row: 4 }, { col: 3, row: 4 }],
        [{ col: 4, row: 6 }, { col: 4, row: 4 }, { col: 4, row: 5 }],
      ].map(([from, to, expected]) =>
        check(
          `middleOf(${describeCell(from)}, ${describeCell(to)})`,
          () => middleOf(from, to),
          describeCell(expected),
          describeCell,
        ),
      ),
  },
  {
    name: 'canJump',
    file: 'step04-canJump.ts',
    goal: 'Allow only real jumps: two holes, straight, over a peg.',
    hint: 'Math.abs(x) is x without its minus sign. (cols === 2 && rows === 0) || (cols === 0 && rows === 2) is true for a straight jump of two holes.',
    tryIt:
      'A peg only moves by jumping now: two holes, straight over a peg, into an empty hole. But the peg it jumps over stays on the board. You’ll fix that next.',
    checks: ({ canJump }) => {
      const ask = (
        drawing: string,
        from: Cell,
        to: Cell,
        expected: boolean,
        why: string,
      ) => {
        const board = boardFrom(drawing)
        return check(
          `canJump(board, ${describeCell(from)}, ${describeCell(to)})${why}`,
          () => canJump(board, from, to),
          String(expected),
          String,
          board,
        )
      }
      return [
        ask(START, { col: 3, row: 1 }, { col: 3, row: 3 }, true, ''),
        ask(
          START,
          { col: 3, row: 0 },
          { col: 3, row: 3 },
          false,
          ', three holes away',
        ),
        ask(
          MIDDLE,
          { col: 4, row: 6 },
          { col: 2, row: 4 },
          false,
          ', diagonally',
        ),
        ask(
          MIDDLE,
          { col: 3, row: 2 },
          { col: 3, row: 0 },
          false,
          ', with no peg in between',
        ),
        ask(
          MIDDLE,
          { col: 2, row: 4 },
          { col: 2, row: 6 },
          false,
          ', from an empty hole',
        ),
      ]
    },
  },
  {
    name: 'jump',
    file: 'step05-jump.ts',
    goal: 'Take the peg that was jumped over off the board.',
    hint: 'const middle = middleOf(from, to) gives you its cell. Then make next[middle.row][middle.col] false, the same way as the line for from.',
    tryIt:
      'Jump: the peg you jump over comes off the board. This is Peg Solitaire! How few pegs can you leave?',
    checks: ({ jump }) => {
      const jumpOn = (
        drawing: string,
        from: Cell,
        to: Cell,
        expected: string,
      ) => {
        const board = boardFrom(drawing)
        return check(
          `jump(board, ${describeCell(from)}, ${describeCell(to)})`,
          () => jump(board, from, to),
          expected,
          draw,
          board,
        )
      }
      return [
        jumpOn(
          START,
          { col: 3, row: 1 },
          { col: 3, row: 3 },
          draw(boardFrom(AFTER_ONE)),
        ),
        jumpOn(
          MIDDLE,
          { col: 4, row: 4 },
          { col: 4, row: 2 },
          draw(
            boardFrom(`
                  o . o
                  o . o
              o o o o o o o
              o . o o . . o
              o o . o . o o
                  o o .
                  . o o
            `),
          ),
        ),
        check(
          'board after jump(board, { col: 3, row: 1 }, { col: 3, row: 3 })',
          () => {
            const board = start()
            jump(board, { col: 3, row: 1 }, { col: 3, row: 3 })
            return board
          },
          draw(start()),
          draw,
        ),
      ]
    },
  },
  {
    name: 'jumpsFrom',
    file: 'step06-jumpsFrom.ts',
    goal: 'List the holes a peg can jump to.',
    hint: 'The cell two to the left is { col: col - 2, row }. Put it in a list with the other three, then list.filter((to) => canJump(board, cell, to)) keeps the ones canJump allows.',
    tryIt:
      'Pick a peg: the holes it can jump to light up. After a jump, the peg stays picked as long as it can jump again, so you can make a chain of jumps.',
    checks: ({ jumpsFrom }) => {
      const find = (drawing: string, cell: Cell, expected: Cell[]) => {
        const board = boardFrom(drawing)
        return check(
          `jumpsFrom(board, ${describeCell(cell)})`,
          () => jumpsFrom(board, cell),
          describeCells(expected),
          describeCells,
          board,
        )
      }
      return [
        find(START, { col: 3, row: 1 }, [{ col: 3, row: 3 }]),
        find(MIDDLE, { col: 3, row: 3 }, [
          { col: 1, row: 3 },
          { col: 5, row: 3 },
          { col: 3, row: 1 },
        ]),
        find(MIDDLE, { col: 6, row: 4 }, []),
        find(MIDDLE, { col: 1, row: 3 }, []),
      ]
    },
  },
  {
    name: 'pegsLeft',
    file: 'step07-pegsLeft.ts',
    goal: 'Count the pegs on the board.',
    hint: 'Loop over every row, and over every hole in it, and add 1 for each true. Or use board.flat(), which puts all the rows together in one long list, and filter that.',
    tryIt: 'The Pegs number at the top counts down with every jump.',
    checks: ({ pegsLeft }) => {
      const count = (drawing: string, expected: number) => {
        const board = boardFrom(drawing)
        return check(
          'pegsLeft(board)',
          () => pegsLeft(board),
          String(expected),
          String,
          board,
        )
      }
      return [
        count(START, 32),
        count(MIDDLE, 25),
        count(ONE_PEG, 1),
      ]
    },
  },
  {
    name: 'anyJumpLeft',
    file: 'step08-anyJumpLeft.ts',
    goal: 'Find out whether any peg can still jump.',
    hint: 'for (let row = 0; row < board.length; row++) goes through the rows. Inside it, a second loop goes through the columns, while col < board[row].length. jumpsFrom(board, { col, row }).length > 0 is true when that cell has a jump.',
    tryIt:
      'Play until no jump is left: the game ends, and Best keeps the fewest pegs you’ve left.',
    checks: ({ anyJumpLeft }) => {
      const ask = (drawing: string, expected: boolean) => {
        const board = boardFrom(drawing)
        return check(
          'anyJumpLeft(board)',
          () => anyJumpLeft(board),
          String(expected),
          String,
          board,
        )
      }
      return [
        ask(START, true),
        ask(
          `
              . o .
              . . .
          o . . . . . .
          . . . . . . .
          . . . o . . o
              . . .
              . . .
          `,
          false,
        ),
        ask(
          `
              . . .
              . . .
          . . . . . . .
          . . . o . . .
          . . . . . . .
              . . .
              . o o
          `,
          true,
        ),
      ]
    },
  },
  {
    name: 'ratingFor',
    file: 'step09-ratingFor.ts',
    goal: 'Rate a finished game.',
    hint: 'A row of if statements, each with its own return, from the best rating down. pegs === 1 && pegInCenter checks both at once. The last line returns what’s left over.',
    tryIt:
      'Finish a game: the panel over the board rates it now. One peg in the center is perfect, and it’s hard!',
    checks: ({ ratingFor }) =>
      (
        [
          [1, true, 'Perfect!'],
          [1, false, 'Excellent'],
          [2, true, 'Very good'],
          [4, false, 'Good'],
          [9, false, 'Keep trying'],
        ] as const
      ).map(([pegs, pegInCenter, expected]) =>
        check(
          `ratingFor(${pegs}, ${pegInCenter})`,
          () => ratingFor(pegs, pegInCenter),
          quote(expected),
          quote,
        ),
      ),
  },
  {
    name: 'undo',
    file: 'step10-undo.ts',
    goal: 'Go back one jump.',
    hint: 'history.slice(0, -1) is a new list without the last item, and history.length is how many boards there are.',
    tryIt:
      'Make some jumps, then press Undo, or Ctrl+Z: they come back one at a time, all the way to the start. Now go for one peg in the center!',
    checks: ({ undo }) => {
      const first = start()
      const second = boardFrom(AFTER_ONE)
      const third = boardFrom(AFTER_TWO)
      const names = new Map([
        [first, 'start'],
        [second, 'second'],
        [third, 'third'],
      ])
      const describeHistory = (history: readonly Board[]) => {
        const list = history.map((each) => names.get(each) ?? 'another board')
        return `[${list.join(', ')}]`
      }
      return [
        check(
          'undo([start, second, third])',
          () => undo([first, second, third]),
          '[start, second]',
          describeHistory,
        ),
        check(
          'undo(undo([start, second, third]))',
          () => undo(undo([first, second, third])),
          '[start]',
          describeHistory,
        ),
        check('undo([start])', () => undo([first]), '[start]', describeHistory),
        check(
          'history after undo(history)',
          () => {
            const history = [first, second, third]
            undo(history)
            return history
          },
          '[start, second, third]',
          describeHistory,
        ),
      ]
    },
  },
]
