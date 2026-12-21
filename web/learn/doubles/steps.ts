import {
  boardFrom,
  describeRow,
  describeValue,
  draw,
} from '../../src/games/doubles/testBoards.ts'
import type {
  Board,
  Cell,
  GameState,
  MergedRow,
  Moved,
  Row,
  Turn,
} from '../../src/games/doubles/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/doubles/game.ts')

const showBoard = (board: Board): Check['context'] => [
  { label: 'board (. is an empty square)', text: draw(board) },
]

const describeCell = ({ row, col }: Cell) => `{ row: ${row}, col: ${col} }`

/** One square per line, in the order of the list, because the order matters. */
const describeCells = (cells: readonly Cell[]) => {
  if (!Array.isArray(cells)) return describeValue(cells)
  return cells.length === 0 ? 'an empty list' : cells.map(describeCell).join('\n')
}

function describeMerged(result: MergedRow): string {
  if (Array.isArray(result)) return `a list, not { row, points }: ${describeRow(result)}`
  if (typeof result !== 'object' || result === null) return describeValue(result)
  return `row: ${describeRow(result.row)}\npoints: ${describeValue(result.points)}`
}

const merged = (row: Row, points: number) => describeMerged({ row, points })

function describeMoved(result: Moved): string {
  if (Array.isArray(result)) return `a board, not { board, points }:\n${draw(result)}`
  if (typeof result !== 'object' || result === null) return describeValue(result)
  return `${draw(result.board)}\npoints: ${describeValue(result.points)}`
}

const moved = (drawing: string, points: number) =>
  describeMoved({ board: boardFrom(drawing), points })

/** The same board, drawn, when nothing should change it. */
const drawn = (drawing: string) => draw(boardFrom(drawing))

const scattered = boardFrom(`
  2 .  . 4
  . 4  . .
  8 .  2 .
  . .  . 16
`)

const stuck = boardFrom(`
  2 4 2 4
  4 2 4 2
  2 4 2 4
  4 2 4 2
`)

const toMove = boardFrom(`
  2 . 2 .
  . 4 . 4
  2 2 . .
  . . . 2
`)

const numbered = boardFrom(`
   1  2  3  4
   5  6  7  8
   9 10 11 12
  13 14 15 16
`)

const turn = (score: number): Turn => ({
  board: scattered,
  score,
  direction: 'left',
  added: null,
})
const played: GameState = {
  best: 120,
  bestBefore: 100,
  previous: turn(20),
  present: turn(28),
  keepGoing: false,
  blocked: null,
  undone: false,
  round: 0,
}
const fresh: GameState = { ...played, previous: null, present: turn(0) }

const describeTurn = (state: Turn | null) =>
  state && typeof state === 'object' ? `the turn with score ${state.score}` : describeValue(state)

function describeState(state: GameState): string {
  if (typeof state !== 'object' || state === null) return describeValue(state)
  return [
    `present: ${describeTurn(state.present)}`,
    `previous: ${describeTurn(state.previous)}`,
    `best: ${describeValue(state.best)}`,
  ].join('\n')
}

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'emptyCells',
    file: 'step01-emptyCells.ts',
    goal: 'List the empty squares of the board.',
    hint: 'Use a loop inside a loop: for (let row = 0; row < board.length; row++), and inside it the same for col over board[row]. Where board[row][col] is 0, cells.push({ row, col }). ({ row, col } is short for { row: row, col: col }.)',
    tryIt:
      'Two 2s appear in the top left corner. New game puts them there again: the next step makes it random.',
    checks: ({ emptyCells }) => {
      const on = (board: Board, expected: Cell[]) =>
        check(
          'emptyCells(board)',
          () => emptyCells(board),
          describeCells(expected),
          describeCells,
          showBoard(board),
        )
      return [
        on(boardFrom('. 2 . .\n4 8 2 4\n2 . 16 .\n4 2 8 2'), [
          { row: 0, col: 0 },
          { row: 0, col: 2 },
          { row: 0, col: 3 },
          { row: 2, col: 1 },
          { row: 2, col: 3 },
        ]),
        on(boardFrom('2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 .'), [{ row: 3, col: 3 }]),
        on(stuck, []),
      ]
    },
  },
  {
    name: 'addRandomTile',
    file: 'step02-addRandomTile.ts',
    goal: 'Put a 2 or a 4 on a random empty square.',
    hint: 'cells[Math.floor(random() * cells.length)] is a random square from the list. random() < 0.9 ? 2 : 4 is a 2 nine times in ten, and otherwise a 4.',
    tryIt:
      'Press New game a few times: the two tiles land somewhere new each time, and now and then one is a 4. The arrows still do nothing.',
    checks: ({ addRandomTile }) => {
      const add = (random: number, expected: string) =>
        check(
          `addRandomTile(board, () => ${random})`,
          () => addRandomTile(scattered, () => random),
          drawn(expected),
          draw,
          showBoard(scattered),
        )
      return [
        add(0, '2 2 . 4\n. 4 . .\n8 . 2 .\n. . . 16'),
        add(0.99, '2 . . 4\n. 4 . .\n8 . 2 .\n. . 4 16'),
        add(0.5, '2 . . 4\n. 4 . .\n8 2 2 .\n. . . 16'),
        check(
          'addRandomTile(board, () => 0), on a full board',
          () => addRandomTile(stuck, () => 0),
          draw(stuck),
          draw,
          showBoard(stuck),
        ),
        check(
          'board after addRandomTile(board, () => 0.99)',
          () => {
            const board = scattered.map((row) => [...row])
            addRandomTile(board, () => 0.99)
            return board
          },
          draw(scattered),
          draw,
        ),
      ]
    },
  },
  {
    name: 'slideRow',
    file: 'step03-slideRow.ts',
    goal: 'Slide the tiles of a row to the left.',
    hint: 'row.filter((value) => value !== 0) makes a new list with only the tiles. Then push 0s onto the end of it until it is as long as row.',
    tryIt:
      'Press any arrow: the tiles slide left, and a new tile appears. Every arrow goes left for now, so the tiles soon get stuck: press New game for more.',
    checks: ({ slideRow }) => {
      const slide = (row: Row, expected: Row) =>
        check(
          `slideRow(${describeRow(row)})`,
          () => slideRow(row),
          describeRow(expected),
          describeRow,
        )
      return [
        slide([0, 2, 0, 4], [2, 4, 0, 0]),
        slide([2, 0, 0, 2], [2, 2, 0, 0]),
        slide([0, 0, 0, 8], [8, 0, 0, 0]),
        slide([2, 4, 8, 16], [2, 4, 8, 16]),
        check(
          'row after slideRow(row), where row is [0, 2, 0, 4]',
          () => {
            const row = [0, 2, 0, 4]
            slideRow(row)
            return row
          },
          '[0, 2, 0, 4]',
          describeRow,
        ),
      ]
    },
  },
  {
    name: 'mergeRow',
    file: 'step04-mergeRow.ts',
    goal: 'Merge equal neighbors into one tile worth double.',
    hint: 'In a for loop over index, the test is result[index] !== 0 && result[index] === result[index + 1]. result[index] *= 2 doubles a number. Don’t forget slideRow(result) at the end.',
    tryIt:
      'Slide two equal tiles together: they become one, worth double. Every arrow still goes left, so press New game when nothing moves. Score stays at 0: that’s the next step.',
    checks: ({ mergeRow }) => {
      const merge = (row: Row, expected: Row, points: number) =>
        check(
          `mergeRow(${describeRow(row)})`,
          () => mergeRow(row),
          merged(expected, points),
          describeMerged,
        )
      return [
        merge([2, 2, 4, 0], [4, 4, 0, 0], 4),
        merge([2, 2, 2, 2], [4, 4, 0, 0], 8),
        merge([8, 8, 8, 0], [16, 8, 0, 0], 16),
        merge([2, 4, 2, 4], [2, 4, 2, 4], 0),
        check(
          'row after mergeRow(row), where row is [2, 2, 4, 0]',
          () => {
            const row = [2, 2, 4, 0]
            mergeRow(row)
            return row
          },
          '[2, 2, 4, 0]',
          describeRow,
        ),
      ]
    },
  },
  {
    name: 'moveLeft',
    file: 'step05-moveLeft.ts',
    goal: 'Move every row left and add up the points.',
    hint: 'Start with const rows = [] and let points = 0. In a for (const row of board) loop, const merged = mergeRow(slideRow(row)); push merged.row onto rows and add merged.points to points. Return { board: rows, points }.',
    tryIt:
      'Merge some tiles: Score goes up by the number on every new tile, and Best keeps your highest score.',
    checks: ({ moveLeft }) => {
      const move = (drawing: string, expected: string, points: number) => {
        const board = boardFrom(drawing)
        return check(
          'moveLeft(board)',
          () => moveLeft(board),
          moved(expected, points),
          describeMoved,
          showBoard(board),
        )
      }
      return [
        move('2 2 . .\n4 . 4 .\n. . . 2\n8 4 2 .', '4 . . .\n8 . . .\n2 . . .\n8 4 2 .', 12),
        move('2 2 2 2\n. . . .\n16 16 . 4\n. . . .', '4 4 . .\n. . . .\n32 4 . .\n. . . .', 40),
        move('. 2 . 4\n. . . .\n4 . . 2\n. . . .', '2 4 . .\n. . . .\n4 2 . .\n. . . .', 0),
        check(
          'board after moveLeft(board)',
          () => {
            const board = toMove.map((row) => [...row])
            moveLeft(board)
            return board
          },
          draw(toMove),
          draw,
        ),
      ]
    },
  },
  {
    name: 'rotate',
    file: 'step06-rotate.ts',
    goal: 'Turn the board a quarter turn clockwise.',
    hint: 'Row i of the turned board is column i of the old one, read from the bottom up. board.map((row) => row[i]) is column i from the top down, and .reverse() turns that list around. Do it for every i, with board.map((_, i) => …) or a loop.',
    tryIt:
      'Press →: the tiles slide right. Behind the scenes, the board turns round, slides left and turns back. ↑ and ↓ still go left.',
    checks: ({ rotate }) => [
      check(
        'rotate(board)',
        () => rotate(numbered),
        drawn('13 9 5 1\n14 10 6 2\n15 11 7 3\n16 12 8 4'),
        draw,
        showBoard(numbered),
      ),
      check(
        'rotate(board)',
        () => rotate(scattered),
        drawn('. 8 . 2\n. . 4 .\n. 2 . .\n16 . . 4'),
        draw,
        showBoard(scattered),
      ),
      check(
        'rotate(rotate(rotate(rotate(board))))',
        () => rotate(rotate(rotate(rotate(numbered)))),
        draw(numbered),
        draw,
        showBoard(numbered),
      ),
      check(
        'board after rotate(board)',
        () => {
          const board = numbered.map((row) => [...row])
          rotate(board)
          return board
        },
        draw(numbered),
        draw,
      ),
    ],
  },
  {
    name: 'move',
    file: 'step07-move.ts',
    goal: 'Make every arrow work: turn, move left, turn back.',
    hint: 'One quarter turn puts the bottom edge on the left, so down needs 1 turn and up needs 3. let turned = board, then for (let i = 0; i < turns; i++) turned = rotate(turned). After moveLeft, turn its board 4 - turns more times.',
    tryIt:
      'All four arrows work, and so do swipes on a touch screen. This is Doubles! Make a 1024 if you can.',
    checks: ({ move }) => {
      const slide = (direction: 'left' | 'right' | 'up' | 'down', expected: string, points: number) =>
        check(
          `move(board, '${direction}')`,
          () => move(toMove, direction),
          moved(expected, points),
          describeMoved,
          showBoard(toMove),
        )
      return [
        slide('left', '4 . . .\n8 . . .\n4 . . .\n2 . . .', 16),
        slide('right', '. . . 4\n. . . 8\n. . . 4\n. . . 2', 16),
        slide('up', '4 4 2 4\n. 2 . 2\n. . . .\n. . . .', 4),
        slide('down', '. . . .\n. . . .\n. 4 . 4\n4 2 2 2', 4),
        check(
          "board after move(board, 'up')",
          () => {
            const board = toMove.map((row) => [...row])
            move(board, 'up')
            return board
          },
          draw(toMove),
          draw,
        ),
      ]
    },
  },
  {
    name: 'canMove',
    file: 'step08-canMove.ts',
    goal: 'Find out whether any move is left.',
    hint: 'return emptyCells(board).length > 0 || … puts the tests together: || means “or”, and it stops at the first one that is true.',
    tryIt:
      'Play until the board is full and nothing can merge: the game tells you it’s over, and New game starts another.',
    checks: ({ canMove }) => {
      const on = (note: string, board: Board, expected: boolean) =>
        check(`canMove(board), ${note}`, () => canMove(board), String(expected), String, showBoard(board))
      return [
        on('a full board without pairs', stuck, false),
        on('two 8s side by side', boardFrom('2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 8 8'), true),
        on('two 16s one above the other', boardFrom('2 4 2 16\n4 2 4 16\n2 4 2 4\n4 2 4 2'), true),
        on('one empty square', boardFrom('2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 .'), true),
      ]
    },
  },
  {
    name: 'highestTile',
    file: 'step09-highestTile.ts',
    goal: 'Find the highest number on the board.',
    hint: 'Start with let highest = 0, and loop over every number on the board, keeping the bigger one. Or: board.flat() puts all the rows in one list, and Math.max(0, ...list) is the biggest number in it.',
    tryIt:
      'The numbers above the board light up as far as your highest tile. Make a 1024 and the game congratulates you, then lets you keep going.',
    checks: ({ highestTile }) => {
      const on = (board: Board, expected: number) =>
        check('highestTile(board)', () => highestTile(board), String(expected), String, showBoard(board))
      return [
        on(scattered, 16),
        on(boardFrom('128 2 . .\n4 . . .\n. . . .\n. . . 2'), 128),
        on(boardFrom('2 4 2 4\n4 1024 4 2\n2 4 512 4\n4 2 4 2'), 1024),
        on(boardFrom('. . . .\n. . . .\n. . . .\n. . . .'), 0),
      ]
    },
  },
  {
    name: 'undo',
    file: 'step10-undo.ts',
    goal: 'Take back the last move.',
    hint: 'if (!state.previous) return state. Then { ...state, present: state.previous, previous: null } copies state and replaces two of its parts.',
    tryIt:
      'Make a move, then press Undo, or U on the keyboard: the move and its new tile are gone. Press it again: only one move can be taken back.',
    checks: ({ undo }) => [
      check(
        'undo(state), where the score was 20 and is now 28',
        () => undo(played),
        'present: the turn with score 20\nprevious: null\nbest: 120',
        describeState,
      ),
      check(
        'undo(undo(state))',
        () => undo(undo(played)),
        'present: the turn with score 20\nprevious: null\nbest: 120',
        describeState,
      ),
      check(
        'undo(state), where previous is null',
        () => undo(fresh) === fresh,
        'the same state',
        (isSame) => (isSame ? 'the same state' : 'a different state'),
      ),
      check(
        'state after undo(state)',
        () => {
          undo(played)
          return played
        },
        'present: the turn with score 28\nprevious: the turn with score 20\nbest: 120',
        describeState,
      ),
    ],
  },
]
