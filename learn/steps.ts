import { boardFrom, draw } from '../src/testBoards.ts'
import type { Board, Cell, GameState, Tile } from '../src/types.ts'

type Game = typeof import('../src/game.ts')

export interface Check {
  /** The call to show to the learner. */
  call: string
  /** The board the call is about, if any. */
  board?: Board
  expected: string
  /** Makes the call and describes the result in the same way as `expected`. */
  run: () => string
}

export interface Step {
  name: keyof Game
  file: string
  goal: string
  hint: string
  /** What is new in the game once this step works. */
  tryIt: string
  checks: (game: Game) => Check[]
}

function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  board?: Board,
): Check {
  return {
    call,
    board,
    expected,
    run: () => {
      const result = run()
      return result === undefined ? 'undefined' : describe(result)
    },
  }
}

const describeTile = (tile: Tile | undefined) =>
  `the tile with id ${tile?.id} and color ${tile?.color}`

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  cells.map(describeCell).sort().join('\n') || 'an empty list'

const describeGroupOn = (board: Board) => (group: readonly Tile[]) =>
  `${draw(board, group)}\n(${group.length} in the list)`

const [a, b, c]: Tile[] = [
  { id: 0, color: 1 },
  { id: 1, color: 2 },
  { id: 2, color: 1 },
]
const describeNames = (tiles: readonly Tile[]) =>
  `[${tiles.map((tile) => 'abc'[tile.id]).join(', ')}]`

const small = boardFrom(`
  3 . 0
  0 1 2
`)

const mixed = boardFrom(`
  2 1 0 1
  0 1 1 2
  1 1 0 1
`)

const winding = boardFrom(`
  1 1 1 0 1
  1 0 1 0 1
  1 0 1 1 1
  0 0 2 2 0
`)

const turn = (score: number) => ({ board: small, score, isRecord: false })
const played: GameState = {
  colors: 4,
  best: { 3: 0, 4: 99, 5: 0 },
  past: [turn(0), turn(4)],
  present: turn(13),
}
const fresh: GameState = { ...played, past: [], present: turn(0) }

const describeState = ({ past, present, best }: GameState) =>
  [
    `past scores: ${past.map((each) => each.score).join(', ') || 'none'}`,
    `present score: ${present.score}`,
    `best score: ${best[4]}`,
  ].join('\n')

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step[] = [
  {
    name: 'randomColor',
    file: 'step01-randomColor.ts',
    goal: 'Give every tile a random color.',
    hint: 'Multiply random() by the number of colors, then round down with Math.floor.',
    tryIt: 'The board is full of colors. Press New game for another one.',
    checks: ({ randomColor }) => [
      check('randomColor(4, () => 0)', () => randomColor(4, () => 0), '0'),
      check('randomColor(4, () => 0.5)', () => randomColor(4, () => 0.5), '2'),
      check('randomColor(4, () => 0.99)', () => randomColor(4, () => 0.99), '3'),
      check('randomColor(3, () => 0.5)', () => randomColor(3, () => 0.5), '1'),
    ],
  },
  {
    name: 'tileAt',
    file: 'step02-tileAt.ts',
    goal: 'Find the tile at a column and row.',
    hint: 'board[col] is a column, and column[row] is a tile. If the column doesn’t exist, board[col] is undefined, and reading a row from that crashes. Writing ?.[row] instead of [row] prevents it.',
    tryIt: 'Move the mouse over the board: the tile under it lights up.',
    checks: ({ tileAt }) => {
      const find = (col: number, row: number, expected: string) =>
        check(
          `tileAt(board, { col: ${col}, row: ${row} })`,
          () => tileAt(small, { col, row }),
          expected,
          describeTile,
          small,
        )
      return [
        find(0, 0, describeTile(small[0][0])),
        find(2, 1, describeTile(small[2][1])),
        find(1, 1, 'undefined'),
        find(-1, 0, 'undefined'),
        find(99, 0, 'undefined'),
      ]
    },
  },
  {
    name: 'removeFromColumn',
    file: 'step03-removeFromColumn.ts',
    goal: 'Take tiles out of a column.',
    hint: 'column.filter(…) makes a new list of the tiles for which your test is true, and tiles.includes(tile) tells you whether a tile has to go.',
    tryIt: 'Click some tiles: they disappear, and the ones above fall down.',
    checks: ({ removeFromColumn }) => [
      check(
        'removeFromColumn([a, b, c], [b])',
        () => removeFromColumn([a, b, c], [b]),
        '[a, c]',
        describeNames,
      ),
      check(
        'removeFromColumn([a, b, c], [a]), where a and c have the same color',
        () => removeFromColumn([a, b, c], [a]),
        '[b, c]',
        describeNames,
      ),
      check(
        'removeFromColumn([a, b], [a, b, c])',
        () => removeFromColumn([a, b], [a, b, c]),
        '[]',
        describeNames,
      ),
      check(
        'removeFromColumn([a, b], [c])',
        () => removeFromColumn([a, b], [c]),
        '[a, b]',
        describeNames,
      ),
      check(
        'column after removeFromColumn(column, [b])',
        () => {
          const column = [a, b, c]
          removeFromColumn(column, [b])
          return column
        },
        '[a, b, c]',
        describeNames,
      ),
    ],
  },
  {
    name: 'neighborsOf',
    file: 'step04-neighborsOf.ts',
    goal: 'List the four cells around a cell.',
    hint: 'The cell on the left is { col: col - 1, row: row }. Return a list with that one and three more like it.',
    tryIt:
      'Move the mouse over the board: a plus lights up. Click to blast it away! The text under the board still thinks it’s all one color. You’ll fix that next.',
    checks: ({ neighborsOf }) => [
      check(
        'neighborsOf({ col: 2, row: 3 })',
        () => neighborsOf({ col: 2, row: 3 }),
        describeCells([
          { col: 1, row: 3 },
          { col: 3, row: 3 },
          { col: 2, row: 2 },
          { col: 2, row: 4 },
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
    name: 'matchingNeighbors',
    file: 'step05-matchingNeighbors.ts',
    goal: 'Keep only the neighbors of the same color.',
    hint: 'First get the color at cell with tileAt(board, cell)?.color. Then filter the neighbors: keep the ones for which tileAt(board, neighbor)?.color is that same color.',
    tryIt:
      'Move the mouse over the board: now only neighbors of the same color light up, but never further than one step away.',
    checks: ({ matchingNeighbors }) => {
      const find = (cell: Cell, expected: Cell[]) =>
        check(
          `matchingNeighbors(board, ${describeCell(cell)})`,
          () => matchingNeighbors(mixed, cell),
          describeCells(expected),
          describeCells,
          mixed,
        )
      return [
        find({ col: 1, row: 1 }, [
          { col: 2, row: 1 },
          { col: 1, row: 0 },
          { col: 1, row: 2 },
        ]),
        find({ col: 0, row: 0 }, [{ col: 1, row: 0 }]),
        find({ col: 3, row: 2 }, []),
      ]
    },
  },
  {
    name: 'groupAt',
    file: 'step06-groupAt.ts',
    goal: 'Follow the matching neighbors until you have the whole group.',
    hint: 'Inside visit, const tile = tileAt(board, cell) looks up the tile, and matchingNeighbors(board, cell).forEach(visit) visits all the matching neighbors.',
    tryIt:
      'Whole groups light up, however they twist and turn. Click a big one. This is SameGame!',
    checks: ({ groupAt }) => {
      const find = (board: Board, cell: Cell, expected: string, size: number) =>
        check(
          `groupAt(board, ${describeCell(cell)})`,
          () => groupAt(board, cell),
          `${expected}\n(${size} in the list)`,
          describeGroupOn(board),
          board,
        )
      return [
        find(mixed, { col: 0, row: 0 }, '. 1 . .\n. 1 1 .\n1 1 . .', 5),
        find(
          winding,
          { col: 0, row: 1 },
          '1 1 1 . 1\n1 . 1 . 1\n1 . 1 1 1\n. . . . .',
          11,
        ),
        find(mixed, { col: 3, row: 0 }, '. . . .\n. . . .\n. . . 1', 1),
        find(mixed, { col: 0, row: 9 }, '. . . .\n. . . .\n. . . .', 0),
      ]
    },
  },
  {
    name: 'isRemovable',
    file: 'step07-isRemovable.ts',
    goal: 'Allow only groups of two or more tiles.',
    hint: 'One character is enough.',
    tryIt: 'Single tiles no longer light up, and clicking them does nothing.',
    checks: ({ isRemovable }) => [
      check('isRemovable([a])', () => isRemovable([a]), 'false'),
      check('isRemovable([a, c])', () => isRemovable([a, c]), 'true'),
      check('isRemovable([])', () => isRemovable([]), 'false'),
    ],
  },
  {
    name: 'closeGaps',
    file: 'step08-closeGaps.ts',
    goal: 'Take the empty columns off the board.',
    hint: 'Use filter again, this time on the board. A column is empty when its length is 0.',
    tryIt:
      'Clear a whole column: the rest slides over to fill the gap. It’s quickest with 3 colors.',
    checks: ({ closeGaps }) => {
      const gaps = boardFrom(`
        1 . 2 .
        0 . 1 .
      `)
      return [
        check('closeGaps(board)', () => closeGaps(gaps), '1 2\n0 1', draw, gaps),
        check('closeGaps(board)', () => closeGaps(small), draw(small), draw, small),
      ]
    },
  },
  {
    name: 'countTiles',
    file: 'step09-countTiles.ts',
    goal: 'Count the tiles that are left.',
    hint: 'Add up the length of every column in a loop. Or use board.flat(), which puts all the columns together in one long list.',
    tryIt: 'The Tiles number at the top counts down as you play.',
    checks: ({ countTiles }) => [
      check('countTiles(board)', () => countTiles(small), '5', String, small),
      check('countTiles(board)', () => countTiles(mixed), '12', String, mixed),
      check('countTiles([])', () => countTiles([]), '0'),
    ],
  },
  {
    name: 'groupScore',
    file: 'step10-groupScore.ts',
    goal: 'Give points for a group.',
    hint: 'In JavaScript, x ** 2 is x times x. Don’t forget the parentheses around size - 2.',
    tryIt:
      'You can score now! The text under the board shows what a group is worth before you click it.',
    checks: ({ groupScore }) =>
      [
        [3, 1],
        [2, 0],
        [5, 9],
        [12, 100],
      ].map(([size, points]) =>
        check(`groupScore(${size})`, () => groupScore(size), String(points)),
      ),
  },
  {
    name: 'hasMoves',
    file: 'step11-hasMoves.ts',
    goal: 'Find out whether the game is over.',
    hint: 'Loop over every column, and over every row in that column. As soon as matchingNeighbors(board, { col, row }) isn’t empty, return true. After the loops, return false.',
    tryIt:
      'Play until no groups are left. The game tells you it’s over and remembers your best score.',
    checks: ({ hasMoves }) => {
      const on = (drawing: string, expected: string) => {
        const board = boardFrom(drawing)
        return check(
          'hasMoves(board)',
          () => hasMoves(board),
          expected,
          String,
          board,
        )
      }
      return [
        on('0 1 0\n1 0 1', 'false'),
        on('0 1 2\n1 2 2', 'true'),
        on('0 1 2\n1 0 2', 'true'),
        check('hasMoves([])', () => hasMoves([]), 'false'),
      ]
    },
  },
  {
    name: 'clampCell',
    file: 'step12-clampCell.ts',
    goal: 'Keep the keyboard cursor on the tiles.',
    hint: 'Math.max(0, Math.min(value, highest)) keeps a value between 0 and highest. The highest column is board.length - 1. Use ?. when you read the column’s length, because an empty board has no columns.',
    tryIt:
      'Click the board once, then play with the arrow keys and Enter. No mouse needed.',
    checks: ({ clampCell }) => {
      const clamp = (cell: Cell, expected: Cell) =>
        check(
          `clampCell(board, ${describeCell(cell)})`,
          () => clampCell(small, cell),
          describeCell(expected),
          describeCell,
          small,
        )
      return [
        clamp({ col: 2, row: 1 }, { col: 2, row: 1 }),
        clamp({ col: 3, row: 0 }, { col: 2, row: 0 }),
        clamp({ col: 1, row: 5 }, { col: 1, row: 0 }),
        clamp({ col: -1, row: -1 }, { col: 0, row: 0 }),
        check(
          'clampCell([], { col: 3, row: 3 })',
          () => clampCell([], { col: 3, row: 3 }),
          describeCell({ col: 0, row: 0 }),
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'undo',
    file: 'step13-undo.ts',
    goal: 'Go back one turn.',
    hint: 'state.past.at(-1) is the last turn in past, and state.past.slice(0, -1) is a new list without it. { ...state, present: … } copies state and replaces present.',
    tryIt: 'Remove a few groups, then press Undo: the tiles come flying back.',
    checks: ({ undo }) => [
      check(
        'undo(state), where the scores were 0, 4 and 13',
        () => undo(played),
        'past scores: 0\npresent score: 4\nbest score: 99',
        describeState,
      ),
      check(
        'undo(undo(state))',
        () => undo(undo(played)),
        'past scores: none\npresent score: 0\nbest score: 99',
        describeState,
      ),
      check(
        'undo(state), where past is empty',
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
        'past scores: 0, 4\npresent score: 13\nbest score: 99',
        describeState,
      ),
    ],
  },
]
