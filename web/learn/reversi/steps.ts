import { boardFrom, draw } from '../../src/games/reversi/testBoards.ts'
import type { Marks } from '../../src/games/reversi/testBoards.ts'
import type {
  Board,
  Cell,
  Direction,
  DiscCounts,
  Player,
  Square,
} from '../../src/games/reversi/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/reversi/game.ts')

/** A check that can show the board it's about, with some cells marked. */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
  marks: Marks = [],
): Check {
  const label = marks.length > 0 ? 'board (+ is the cell)' : 'board'
  return baseCheck(
    call,
    run,
    expected,
    describe,
    board && [{ label, text: draw(board, marks) }],
  )
}

/** Players in quotes, as they are written in the code. */
const describeSquare = (square: Square | undefined) =>
  typeof square === 'string' ? `'${square}'` : String(square)

const describeCell = (cell: Cell | null | undefined) =>
  cell === null || cell === undefined
    ? String(cell)
    : `{ col: ${cell.col}, row: ${cell.row} }`

const describeDirection = describeCell as (direction: Direction) => string

/** The cells drawn as * on the board, and how many the list has. */
const describeCellsOn =
  (board: Board, cell?: Cell) => (cells: readonly Cell[]) => {
    if (!Array.isArray(cells)) return String(cells)
    const marks: Marks = cell ? [['*', cells], ['+', [cell]]] : [['*', cells]]
    const noun = cells.length === 1 ? 'cell' : 'cells'
    return `${draw(board, marks)}\n(${cells.length} ${noun} in the list)`
  }

const describeCounts = (counts: DiscCounts) =>
  typeof counts === 'object' && counts !== null
    ? `{ yellow: ${counts.yellow}, purple: ${counts.purple} }`
    : String(counts)

const empty = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

const start = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . P Y . . .
  . . . Y P . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** The start, with a yellow disc on { col: 2, row: 3 }. */
const startPlusOne = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . Y P Y . . .
  . . . Y P . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** The start, after yellow played on { col: 2, row: 3 }. */
const startFlipped = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . Y Y Y . . .
  . . . Y P . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Yellow on { col: 2, row: 3 } has a line to check in every direction. */
const lines = boardFrom(`
  . . P . . . . .
  Y . P . . . . .
  . P P . . . . .
  . Y . P P P Y .
  . P . P . . . .
  . . . . Y . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Yellow has no move here, purple has three. */
const blocked = boardFrom(`
  Y Y Y . . . . .
  Y P Y . . . . .
  Y Y Y . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

const allYellow = boardFrom(`
  Y Y Y . . . . .
  Y Y Y . . . . .
  Y Y Y . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Yellow could play on { col: 4, row: 3 }, if it were empty. */
const oneRow = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . Y P P . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
`)

/** Yellow's first move flips one disc, its second one three. */
const greedy = boardFrom(`
  . . . . . . . .
  . . . . . . . .
  . . . . . . . .
  . Y P . . . . .
  . . . . . . . .
  . . . . . . . .
  . P P P Y . . .
  . . . . . . . .
`)

const full = boardFrom(`
  Y Y Y Y Y Y Y Y
  Y Y Y Y Y Y Y Y
  Y Y Y P P Y Y Y
  Y Y P P P P Y Y
  Y P P P P P P Y
  P P P P P P P P
  P P P P Y Y P P
  P P P P Y Y Y P
`)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'pieceAt',
    file: 'step01-pieceAt.ts',
    goal: 'Find out what is on a square.',
    hint: 'board[row] is a row, and board[row][col] is a square. Off the board, board[row] is undefined, and reading [col] from that crashes: write ?.[col] instead. Then ?? null turns undefined into null.',
    tryIt:
      'The four discs in the middle appear: yellow discs and purple rings. The dots mark where you may play. For now that’s every empty square, and clicking does nothing yet.',
    checks: ({ pieceAt }) => {
      const find = (cell: Cell, expected: Square) =>
        check(
          `pieceAt(board, ${describeCell(cell)})`,
          () => pieceAt(lines, cell),
          describeSquare(expected),
          describeSquare,
          lines,
        )
      return [
        find({ col: 2, row: 0 }, 'purple'),
        find({ col: 0, row: 1 }, 'yellow'),
        find({ col: 0, row: 0 }, null),
        find({ col: 8, row: 3 }, null),
        find({ col: 2, row: -1 }, null),
      ]
    },
  },
  {
    name: 'nextCell',
    file: 'step02-nextCell.ts',
    goal: 'Take one step from a cell in a direction.',
    hint: 'Return a new object, with the column of cell plus the column of direction, and the same for the row: { col: cell.col + direction.col, row: … }',
    tryIt:
      'Click the board, or move to it with the Tab key, and press the arrow keys: a white frame moves from square to square.',
    checks: ({ nextCell }) => {
      const step = (cell: Cell, direction: Direction, expected: Cell) =>
        check(
          `nextCell(${describeCell(cell)}, ${describeDirection(direction)})`,
          () => nextCell(cell, direction),
          describeCell(expected),
          describeCell,
        )
      return [
        step({ col: 3, row: 4 }, { col: 1, row: 0 }, { col: 4, row: 4 }),
        step({ col: 3, row: 4 }, { col: -1, row: 1 }, { col: 2, row: 5 }),
        step({ col: 0, row: 7 }, { col: 0, row: 1 }, { col: 0, row: 8 }),
        check(
          'cell after nextCell(cell, { col: 1, row: 1 })',
          () => {
            const cell = { col: 3, row: 4 }
            nextCell(cell, { col: 1, row: 1 })
            return cell
          },
          describeCell({ col: 3, row: 4 }),
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'placeDiscs',
    file: 'step03-placeDiscs.ts',
    goal: 'Put a disc of one player on each of some cells.',
    hint: 'board.map((squares) => [...squares]) copies every row. Then a for (const cell of cells) loop can put the disc in the copy: copy[cell.row][cell.col] = player.',
    tryIt:
      'Click an empty square, or press Enter on it: a disc appears there. The computer answers on the first free square from the top left. Nothing flips yet.',
    checks: ({ placeDiscs }) => {
      // A new copy for every check, so that a function that changes the board
      // can't spoil the checks after it.
      const fresh = () => start.map((squares) => [...squares])
      return [
        check(
          "placeDiscs(board, [{ col: 2, row: 3 }], 'yellow')",
          () => placeDiscs(fresh(), [{ col: 2, row: 3 }], 'yellow'),
          draw(startPlusOne),
          draw,
          start,
        ),
        check(
          "placeDiscs(board, [{ col: 2, row: 3 }, { col: 3, row: 3 }], 'yellow')",
          () =>
            placeDiscs(
              fresh(),
              [
                { col: 2, row: 3 },
                { col: 3, row: 3 },
              ],
              'yellow',
            ),
          draw(startFlipped),
          draw,
          start,
        ),
        check(
          "placeDiscs(board, [], 'purple')",
          () => placeDiscs(fresh(), [], 'purple'),
          draw(start),
          draw,
          start,
        ),
        check(
          "board after placeDiscs(board, [{ col: 5, row: 4 }], 'purple')",
          () => {
            const board = fresh()
            placeDiscs(board, [{ col: 5, row: 4 }], 'purple')
            return board
          },
          draw(start),
          draw,
          start,
        ),
      ]
    },
  },
  {
    name: 'flipsInDirection',
    file: 'step04-flipsInDirection.ts',
    goal: 'Find the discs that a new disc traps in one direction.',
    hint: 'Keep the cell you are on in a variable: let current = cell. Then for (let steps = 1; steps < 8; steps++) { current = nextCell(current, direction) … } walks one step each time round. Use return inside the loop as soon as you know the answer.',
    tryIt:
      'Click the square just left of the upper purple ring in the middle: the ring flips to yellow! Point at a square to see what a move there would flip. So far, only lines to the right of the new disc flip.',
    checks: ({ flipsInDirection }) => {
      const look = (cell: Cell, direction: Direction, expected: Cell[]) =>
        check(
          `flipsInDirection(board, ${describeCell(cell)}, ${describeDirection(direction)}, 'yellow')`,
          () => flipsInDirection(lines, cell, direction, 'yellow'),
          describeCellsOn(lines, cell)(expected),
          describeCellsOn(lines, cell),
          lines,
          [['+', [cell]]],
        )
      const cell = { col: 2, row: 3 }
      // An empty square ends the line, even with a yellow disc beyond it.
      const gap = { col: 3, row: 1 }
      return [
        look(cell, { col: 1, row: 0 }, [
          { col: 3, row: 3 },
          { col: 4, row: 3 },
          { col: 5, row: 3 },
        ]),
        look(cell, { col: 1, row: 1 }, [{ col: 3, row: 4 }]),
        look(cell, { col: -1, row: 1 }, []),
        look(cell, { col: 0, row: -1 }, []),
        look(cell, { col: -1, row: 0 }, []),
        look(gap, { col: -1, row: 0 }, []),
      ]
    },
  },
  {
    name: 'flipsFor',
    file: 'step05-flipsFor.ts',
    goal: 'Find the discs that a new disc traps in all eight directions.',
    hint: 'for (const direction of DIRECTIONS) loops over the directions. If flips is your list, flips.push(...cells) adds every cell of the list cells to it at once.',
    tryIt:
      'Lines flip in every direction now. Find a move that flips discs in two directions at once.',
    checks: ({ flipsFor }) => {
      const find = (board: Board, cell: Cell, player: Player, expected: Cell[]) =>
        check(
          `flipsFor(board, ${describeCell(cell)}, ${describeSquare(player)})`,
          () => flipsFor(board, cell, player),
          describeCellsOn(board, cell)(expected),
          describeCellsOn(board, cell),
          board,
          [['+', [cell]]],
        )
      return [
        find(lines, { col: 2, row: 3 }, 'yellow', [
          { col: 1, row: 2 },
          { col: 3, row: 3 },
          { col: 4, row: 3 },
          { col: 5, row: 3 },
          { col: 3, row: 4 },
        ]),
        find(start, { col: 5, row: 4 }, 'yellow', [{ col: 4, row: 4 }]),
        find(start, { col: 2, row: 3 }, 'yellow', [{ col: 3, row: 3 }]),
        find(start, { col: 0, row: 0 }, 'purple', []),
      ]
    },
  },
  {
    name: 'legalMoves',
    file: 'step06-legalMoves.ts',
    goal: 'List the empty squares where a player flips something.',
    hint: 'Join a second test to the if with &&. flipsFor(board, { col, row }, player) lists the discs a disc there would flip: how long is that list when nothing flips?',
    tryIt:
      'The dots only mark squares where something flips, and you can only play there. The computer plays by the rules too.',
    checks: ({ legalMoves }) => {
      const find = (board: Board, player: Player, expected: Cell[]) =>
        check(
          `legalMoves(board, ${describeSquare(player)})`,
          () => legalMoves(board, player),
          describeCellsOn(board)(expected),
          describeCellsOn(board),
          board,
        )
      return [
        find(start, 'yellow', [
          { col: 3, row: 2 },
          { col: 2, row: 3 },
          { col: 5, row: 4 },
          { col: 4, row: 5 },
        ]),
        find(start, 'purple', [
          { col: 4, row: 2 },
          { col: 5, row: 3 },
          { col: 2, row: 4 },
          { col: 3, row: 5 },
        ]),
        find(oneRow, 'yellow', [{ col: 5, row: 3 }]),
        find(blocked, 'yellow', []),
      ]
    },
  },
  {
    name: 'countDiscs',
    file: 'step07-countDiscs.ts',
    goal: 'Count the discs of each player.',
    hint: 'Start with const counts = { yellow: 0, purple: 0 }. Loop over every row, and over every square in it. counts[square] is the number for the player named in square, so counts[square] += 1 counts one more.',
    tryIt:
      'The numbers at the top count the discs. Watch them jump with every move.',
    checks: ({ countDiscs }) => {
      const count = (board: Board, yellow: number, purple: number) =>
        check(
          'countDiscs(board)',
          () => countDiscs(board),
          describeCounts({ yellow, purple }),
          describeCounts,
          board,
        )
      return [
        count(start, 2, 2),
        count(lines, 4, 9),
        count(full, 33, 31),
        count(empty, 0, 0),
      ]
    },
  },
  {
    name: 'nextPlayer',
    file: 'step08-nextPlayer.ts',
    goal: 'Find out whose turn it is, or that the game is over.',
    hint: 'legalMoves(board, other).length > 0 tells you whether the other player has a move. Check the other player first, then player, and return null last.',
    tryIt:
      'Play a game to the end: when nobody can move, the game says who won. A player without a move passes, and the text under the board says so.',
    checks: ({ nextPlayer }) => {
      const next = (board: Board, player: Player, expected: Player | null) =>
        check(
          `nextPlayer(board, ${describeSquare(player)})`,
          () => nextPlayer(board, player),
          describeSquare(expected),
          describeSquare,
          board,
        )
      return [
        next(start, 'yellow', 'purple'),
        next(blocked, 'purple', 'purple'),
        next(allYellow, 'yellow', null),
        next(full, 'purple', null),
      ]
    },
  },
  {
    name: 'mostFlips',
    file: 'step09-mostFlips.ts',
    goal: 'Find the move that flips the most discs.',
    hint: 'Before the loop: let best = null and let bestCount = 0. For each move, flipsFor(board, move, player).length is how many it flips. If that beats bestCount, remember the move and its count.',
    tryIt:
      'Choose 1 player and Medium: the computer now flips as many discs as it can each turn. Does that make it good?',
    checks: ({ mostFlips }) => {
      const find = (board: Board, player: Player, expected: Cell | null) =>
        check(
          `mostFlips(board, ${describeSquare(player)})`,
          () => mostFlips(board, player),
          describeCell(expected),
          describeCell,
          board,
        )
      return [
        find(greedy, 'yellow', { col: 0, row: 6 }),
        find(lines, 'yellow', { col: 2, row: 3 }),
        find(blocked, 'yellow', null),
      ]
    },
  },
  {
    name: 'squareValue',
    file: 'step10-squareValue.ts',
    goal: 'Tell how much a square is worth.',
    hint: 'Write small helpers first, such as const isEdge = (n: number) => n === 0 || n === 7. Then return 10 if isEdge(col) && isEdge(row), and so on, from the top of the list down.',
    tryIt:
      'Choose Hard: the computer grabs corners and stays off the squares next to them. Can you still beat it?',
    checks: ({ squareValue }) =>
      (
        [
          [{ col: 7, row: 0 }, 10],
          [{ col: 6, row: 1 }, -2],
          [{ col: 0, row: 6 }, -2],
          [{ col: 3, row: 7 }, 1],
          [{ col: 2, row: 5 }, 0],
        ] as const
      ).map(([cell, value]) =>
        check(
          `squareValue(${describeCell(cell)})`,
          () => squareValue(cell),
          String(value),
        ),
      ),
  },
]
