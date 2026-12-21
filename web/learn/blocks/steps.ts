import {
  cellsIn,
  describeCell,
  describeCells,
  describePiece,
  drawWell,
  wellFrom,
} from '../../src/games/blocks/testWells.ts'
import { BLOCKS, COLS, ROWS, SHAPES } from '../../src/games/blocks/types.ts'
import type {
  Cell,
  Draw,
  Piece,
  Shape,
  Square,
  Well,
} from '../../src/games/blocks/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/blocks/game.ts')

/** A piece of `shape` with its box at `col` and `row`. */
const pieceAt = (
  shape: Shape,
  col: number,
  row: number,
  blocks: readonly Cell[] = BLOCKS[shape],
): Piece => ({ shape, blocks, col, row })

/** Turned blocks, written out so the checks don't depend on `rotate`. */
const T_RIGHT: Cell[] = [
  { col: 1, row: 0 },
  { col: 1, row: 1 },
  { col: 2, row: 1 },
  { col: 1, row: 2 },
]
const T_DOWN: Cell[] = [
  { col: 0, row: 1 },
  { col: 1, row: 1 },
  { col: 2, row: 1 },
  { col: 1, row: 2 },
]
const I_UP: Cell[] = [0, 1, 2, 3].map((row) => ({ col: 2, row }))
const L_LEFT: Cell[] = [
  { col: 0, row: 0 },
  { col: 1, row: 0 },
  { col: 1, row: 1 },
  { col: 1, row: 2 },
]

const emptyWell = wellFrom('. . . . . . . . . .')

const pile = wellFrom(`
  . . . . O O . . . .
  J J J . O O . L L L
`)

/** Two full rows, 17 and 19. */
const twoFull = wellFrom(`
  . . . . . . . . . .
  L L L I I I I T T T
  L Z Z . O O J J J T
  S S T T T O O J Z Z
`)

/** A shaft one column wide, with no room to turn. */
const shaft = wellFrom(
  Array.from({ length: 6 }, () => 'J J J J . J J J J J').join('\n'),
)

const describeWell = (well: Well) => drawWell(well)

const describeRows = (rows: readonly number[]) =>
  Array.isArray(rows) ? `[${rows.join(', ')}]` : String(rows)

/** The bag in the order of SHAPES, because the order doesn't matter. */
const describeBag = (bag: readonly Shape[]) =>
  Array.isArray(bag)
    ? `[${[...bag]
        .sort((a, b) => SHAPES.indexOf(a) - SHAPES.indexOf(b))
        .map((shape) => `'${shape}'`)
        .join(', ')}]`
    : String(bag)

const describeDraw = ({ shape, bag }: Draw) =>
  `{ shape: ${shape === undefined ? 'undefined' : `'${shape}'`}, ` +
  `bag: ${describeBag(bag)} }`

/** What a check about a piece shows: the piece, and the well with it in. */
function about(piece: Piece, well?: Well): Check['context'] {
  return [
    { label: 'piece', text: describePiece(piece) },
    ...(well
      ? [
          {
            label: 'well (# is the piece)',
            text: drawWell(well, cellsIn(piece)),
          },
        ]
      : []),
  ]
}

const showWell = (well: Well, label = 'well'): Check['context'] => [
  { label, text: drawWell(well) },
]

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'movePiece',
    file: 'step01-movePiece.ts',
    goal: 'Move a piece some columns to the side and some rows down.',
    hint: '{ ...piece } makes a new object with everything piece has. Anything you write after it takes the place of what was copied: { ...piece, col: piece.col + dx }.',
    tryIt:
      'Press an arrow key: a square falls down the well, and Left and Right move it. It slides out through the walls, and it vanishes when it lands. Those come next.',
    checks: ({ movePiece }) => {
      const t = pieceAt('T', 3, 0)
      const move = (dx: number, dy: number, expected: Piece) =>
        check(
          `movePiece(piece, ${dx}, ${dy})`,
          () => movePiece(t, dx, dy),
          describePiece(expected),
          describePiece,
          about(t),
        )
      return [
        move(0, 1, pieceAt('T', 3, 1)),
        move(-1, 0, pieceAt('T', 2, 0)),
        move(2, 5, pieceAt('T', 5, 5)),
        check(
          'piece after movePiece(piece, 1, 1)',
          () => {
            const piece = { ...t }
            movePiece(piece, 1, 1)
            return piece
          },
          describePiece(t),
          describePiece,
          about(t),
        ),
      ]
    },
  },
  {
    name: 'cellsOf',
    file: 'step02-cellsOf.ts',
    goal: 'Find the four cells of the well that a piece is on.',
    hint: 'piece.blocks.map((block) => …) makes a new list with one item for each block. To return an object from an arrow function, wrap it in parentheses: (block) => ({ col: …, row: … }).',
    tryIt:
      'Play a few pieces: they have their shapes now, and the Next box shows the one that comes after. They still slide through the walls.',
    checks: ({ cellsOf }) => {
      const cells = (piece: Piece, expected: Cell[], where: string) =>
        check(
          `cellsOf(piece), where piece is ${where}`,
          () => cellsOf(piece),
          describeCells(expected),
          describeCells,
          about(piece),
        )
      return [
        cells(
          pieceAt('T', 0, 0),
          [
            { col: 1, row: 0 },
            { col: 0, row: 1 },
            { col: 1, row: 1 },
            { col: 2, row: 1 },
          ],
          'a T in the top left corner',
        ),
        cells(
          pieceAt('T', 3, 5),
          [
            { col: 4, row: 5 },
            { col: 3, row: 6 },
            { col: 4, row: 6 },
            { col: 5, row: 6 },
          ],
          'a T with its box at { col: 3, row: 5 }',
        ),
        cells(
          pieceAt('I', 3, 0),
          [
            { col: 3, row: 1 },
            { col: 4, row: 1 },
            { col: 5, row: 1 },
            { col: 6, row: 1 },
          ],
          'an I at the top',
        ),
        cells(
          pieceAt('L', 6, 10, L_LEFT),
          [
            { col: 6, row: 10 },
            { col: 7, row: 10 },
            { col: 7, row: 11 },
            { col: 7, row: 12 },
          ],
          'an L that has been turned',
        ),
      ]
    },
  },
  {
    name: 'fits',
    file: 'step03-fits.ts',
    goal: 'Find out whether every cell is inside the well and empty.',
    hint: 'A for…of loop over cells can return false as soon as one cell is off the well or taken, and return true after the loop. Or keep cells.every(…) and join all the conditions with &&. Put the conditions about the walls first: && stops at the first false one, before reading well[row][col].',
    tryIt:
      'Move a piece against a wall: it stops there. Pieces still vanish when they land.',
    checks: ({ fits }) => {
      const middle = cellsIn(pieceAt('T', 3, 5))
      const corners = [
        { col: 0, row: 0 },
        { col: COLS - 1, row: 0 },
        { col: 0, row: ROWS - 1 },
        { col: COLS - 1, row: ROWS - 1 },
      ]
      const outside = [
        { col: -1, row: 5 },
        { col: COLS, row: 5 },
        { col: 5, row: ROWS },
        { col: 5, row: -1 },
      ]
      const onBlock = cellsIn(pieceAt('T', 3, 17))
      const onTop = cellsIn(pieceAt('T', 3, 16))
      const describeAll = (cells: Cell[]) =>
        cells.map((cell) => describeCell(cell)).join(', ')
      /** The cells, and the well with them marked. */
      const show = (well: Well, cells: Cell[]): Check['context'] => [
        { label: 'cells', text: describeCells(cells) },
        { label: 'well (# marks the cells)', text: drawWell(well, cells) },
      ]
      return [
        check(
          'fits(well, cells), where the well is empty and the cells are in the middle',
          () => fits(emptyWell, middle),
          'true',
          String,
          show(emptyWell, middle),
        ),
        check(
          `fits(well, [cell]) for each corner of the empty well: ${describeAll(corners)}`,
          () => corners.map((cell) => fits(emptyWell, [cell])),
          'true, true, true, true',
          (results) => results.join(', '),
        ),
        check(
          `fits(well, [cell]) for a cell just outside each side of the empty well: ${describeAll(outside)}`,
          () => outside.map((cell) => fits(emptyWell, [cell])),
          'false, false, false, false',
          (results) => results.join(', '),
        ),
        check(
          'fits(well, cells), where one of the cells has a block on it',
          () => fits(pile, onBlock),
          'false',
          String,
          show(pile, onBlock),
        ),
        check(
          'fits(well, cells), where the cells are right on top of the blocks',
          () => fits(pile, onTop),
          'true',
          String,
          show(pile, onTop),
        ),
      ]
    },
  },
  {
    name: 'lockPiece',
    file: 'step04-lockPiece.ts',
    goal: 'Put a piece’s blocks into the well, marked with its shape.',
    hint: 'const rows = well.map((row) => [...row]) is a copy you can change. for (const cell of cellsOf(piece)) { … } goes through the cells: set rows[cell.row][cell.col] to piece.shape, and return rows after the loop.',
    tryIt:
      'Pieces land and pile up. Let the pile grow to the top: when a new piece doesn’t fit, the game is over. Full rows stay for now.',
    checks: ({ lockPiece }) => {
      const bottom = pieceAt('T', 3, 18)
      const onPile = pieceAt('T', 3, 16)
      return [
        check(
          'lockPiece(well, piece), where the well is empty',
          () => lockPiece(emptyWell, bottom),
          describeWell(
            wellFrom(`
              . . . . T . . . . .
              . . . T T T . . . .
            `),
          ),
          describeWell,
          about(bottom, emptyWell),
        ),
        check(
          'lockPiece(well, piece), where the piece lies on other blocks',
          () => lockPiece(pile, onPile),
          describeWell(
            wellFrom(`
              . . . . T . . . . .
              . . . T T T . . . .
              . . . . O O . . . .
              J J J . O O . L L L
            `),
          ),
          describeWell,
          about(onPile, pile),
        ),
        check(
          'well after lockPiece(well, piece)',
          () => {
            const well = pile.map((row) => [...row])
            lockPiece(well, onPile)
            return well
          },
          describeWell(pile),
          describeWell,
          about(onPile, pile),
        ),
      ]
    },
  },
  {
    name: 'dropDistance',
    file: 'step05-dropDistance.ts',
    goal: 'Count how many rows a piece can fall before it lands.',
    hint: 'let distance = 0, then while (distance < ROWS && fits(well, cellsOf(movePiece(piece, 0, distance + 1)))) { distance++ }. Each time round, it tries one row further.',
    tryIt:
      'An outline under the piece shows where it will land, and Space drops it there at once.',
    checks: ({ dropDistance }) => {
      const drop = (
        piece: Piece,
        well: Well,
        expected: number,
        where: string,
      ) =>
        check(
          `dropDistance(well, piece), where ${where}`,
          () => dropDistance(well, piece),
          String(expected),
          String,
          about(piece, well),
        )
      return [
        drop(pieceAt('T', 3, 0), emptyWell, 18, 'the well is empty'),
        drop(pieceAt('T', 3, 0), pile, 16, 'the piece is above an O'),
        drop(pieceAt('O', 0, 0), pile, 17, 'the piece is above a J'),
        drop(pieceAt('T', 3, 16), pile, 0, 'the piece has landed already'),
      ]
    },
  },
  {
    name: 'rotate',
    file: 'step06-rotate.ts',
    goal: 'Turn a piece a quarter turn clockwise in its box.',
    hint: 'const size = BOX_SIZES[piece.shape]. Then return { ...piece, blocks: piece.blocks.map((block) => ({ col: …, row: … })) }, with the formula from the comment.',
    tryIt:
      'Press Up or X: the piece turns. Right next to a wall it may not turn yet, if it would poke out.',
    checks: ({ rotate }) => {
      const t = pieceAt('T', 3, 5)
      const i = pieceAt('I', 3, 0)
      return [
        check(
          'rotate(piece), where piece is a T',
          () => rotate(t),
          describePiece(pieceAt('T', 3, 5, T_RIGHT)),
          describePiece,
          about(t),
        ),
        check(
          'rotate(rotate(piece)), where piece is a T',
          () => rotate(rotate(t)),
          describePiece(pieceAt('T', 3, 5, T_DOWN)),
          describePiece,
          about(t),
        ),
        check(
          'rotate(piece), where piece is an I',
          () => rotate(i),
          describePiece(pieceAt('I', 3, 0, I_UP)),
          describePiece,
          about(i),
        ),
        check(
          'piece after rotate(piece)',
          () => {
            const blocks = t.blocks.map((block) => ({ ...block }))
            const piece = { ...t, blocks }
            rotate(piece)
            return piece
          },
          describePiece(t),
          describePiece,
          about(t),
        ),
      ]
    },
  },
  {
    name: 'wallKick',
    file: 'step07-wallKick.ts',
    goal: 'Find a place for a turned piece: where it is, or 1 or 2 columns to the side.',
    hint: 'for (const dx of [0, -1, 1, -2, 2]) { const moved = movePiece(piece, dx, 0); … }. Inside the loop, return moved if fits(well, cellsOf(moved)) is true.',
    tryIt:
      'Move a piece against a wall and turn it: it slides over to make room. Even a long I standing against the wall can lie down.',
    checks: ({ wallKick }) => {
      const kick = (
        piece: Piece,
        well: Well,
        expected: Piece | undefined,
        where: string,
      ) =>
        check(
          `wallKick(well, piece), where ${where}`,
          () => wallKick(well, piece),
          describePiece(expected),
          describePiece,
          about(piece, well),
        )
      return [
        kick(
          pieceAt('T', 3, 5, T_RIGHT),
          emptyWell,
          pieceAt('T', 3, 5, T_RIGHT),
          'the piece fits where it is',
        ),
        kick(
          pieceAt('T', -1, 10, T_DOWN),
          emptyWell,
          pieceAt('T', 0, 10, T_DOWN),
          'the piece pokes out on the left',
        ),
        kick(
          pieceAt('T', 8, 10, T_DOWN),
          emptyWell,
          pieceAt('T', 7, 10, T_DOWN),
          'the piece pokes out on the right',
        ),
        kick(
          pieceAt('I', -2, 10),
          emptyWell,
          pieceAt('I', 0, 10),
          'an I pokes out 2 columns on the left',
        ),
        kick(
          pieceAt('I', 2, 15),
          shaft,
          undefined,
          'an I in a narrow shaft can’t lie down',
        ),
      ]
    },
  },
  {
    name: 'fullRows',
    file: 'step08-fullRows.ts',
    goal: 'Find the rows that have no empty square.',
    hint: 'well.forEach((row, index) => { … }) goes through the rows with their numbers. row.every((square) => square !== null) is true if no square in the row is empty. Push the index of each full row onto a list.',
    tryIt:
      'Fill a whole row: it flashes, and Lines goes up by one. It doesn’t go away yet.',
    checks: ({ fullRows }) => {
      const topFull: Well = [
        Array<Square>(COLS).fill('I'),
        ...emptyWell.slice(1),
      ]
      const rows = (well: Well, expected: number[], where: string) =>
        check(
          `fullRows(well), where ${where}`,
          () => fullRows(well),
          describeRows(expected),
          describeRows,
          showWell(well),
        )
      return [
        rows(emptyWell, [], 'the well is empty'),
        rows(
          wellFrom(`
            . . . . . . . . . .
            Z Z L L L O O I I I
          `),
          [19],
          'the bottom row is full',
        ),
        rows(twoFull, [17, 19], 'two rows are full'),
        rows(topFull, [0], 'the top row is full'),
      ]
    },
  },
  {
    name: 'clearRows',
    file: 'step09-clearRows.ts',
    goal: 'Take rows out of the well, and add as many empty rows on top.',
    hint: 'well.filter((row, index) => !rows.includes(index)) keeps the rows that stay. Then a for loop can push Array(COLS).fill(null) onto a list of empty rows, once for every row that went.',
    tryIt:
      'Fill a row: it flashes and goes, and everything above it moves down. Try clearing two or more at once!',
    checks: ({ clearRows }) => {
      const bottomFull = wellFrom(`
        . . . . . . . . . .
        . . . J . . . . . .
        Z Z L L L O O I I I
      `)
      return [
        check(
          'clearRows(well, [19])',
          () => clearRows(bottomFull, [19]),
          describeWell(wellFrom('. . . J . . . . . .')),
          describeWell,
          showWell(bottomFull),
        ),
        check(
          'clearRows(well, [17, 19])',
          () => clearRows(twoFull, [17, 19]),
          describeWell(wellFrom('L Z Z . O O J J J T')),
          describeWell,
          showWell(twoFull),
        ),
        check(
          'clearRows(well, [])',
          () => clearRows(pile, []),
          describeWell(pile),
          describeWell,
          showWell(pile),
        ),
        check(
          'well after clearRows(well, [17, 19])',
          () => {
            const well = twoFull.map((row) => [...row])
            clearRows(well, [17, 19])
            return well
          },
          describeWell(twoFull),
          describeWell,
          showWell(twoFull),
        ),
      ]
    },
  },
  {
    name: 'scoreFor',
    file: 'step10-scoreFor.ts',
    goal: 'Score points for rows cleared at once, at a level.',
    hint: 'lines * lines is the number of rows times itself. Multiply that by 100 and by level.',
    tryIt:
      'Clear rows and watch the Score. Two rows at once are worth four times as much as one!',
    checks: ({ scoreFor }) =>
      [
        [1, 1, 100],
        [2, 1, 400],
        [4, 1, 1600],
        [3, 5, 4500],
        [0, 3, 0],
      ].map(([lines, level, points]) =>
        check(
          `scoreFor(${lines}, ${level})`,
          () => scoreFor(lines, level),
          String(points),
        ),
      ),
  },
  {
    name: 'speedFor',
    file: 'step11-speedFor.ts',
    goal: 'Make pieces fall faster at higher levels.',
    hint: '(level - 1) / 2 is how much faster than at level 1. Math.min(a, b) gives the smaller of two numbers, so Math.min(speed, 10) is never more than 10.',
    tryIt:
      'Clear ten rows: you reach Level 2, and the pieces fall faster. How far can you get?',
    checks: ({ speedFor }) =>
      [
        [1, 1],
        [2, 1.5],
        [5, 3],
        [19, 10],
        [30, 10],
      ].map(([level, speed]) =>
        check(`speedFor(${level})`, () => speedFor(level), String(speed)),
      ),
  },
  {
    name: 'nextFromBag',
    file: 'step12-nextFromBag.ts',
    goal: 'Pick a random shape from the bag, and take it out.',
    hint: 'const index = Math.floor(random() * shapes.length) is a random position. shapes.filter((shape, each) => each !== index) is a new list without the shape at that position.',
    tryIt:
      'The pieces come in a new order every time, and every seven pieces bring each shape once. Have a good game!',
    checks: ({ nextFromBag }) => {
      const bag: Shape[] = ['T', 'S', 'Z']
      const draw = (from: Shape[], random: number, expected: Draw) =>
        check(
          `nextFromBag(${describeBag(from)}, () => ${random})`,
          () => nextFromBag(from, () => random),
          describeDraw(expected),
          describeDraw,
        )
      return [
        draw(bag, 0, { shape: 'T', bag: ['S', 'Z'] }),
        draw(bag, 0.5, { shape: 'S', bag: ['T', 'Z'] }),
        draw(bag, 0.99, { shape: 'Z', bag: ['T', 'S'] }),
        draw([], 0.5, { shape: 'S', bag: ['I', 'O', 'T', 'Z', 'J', 'L'] }),
        check(
          "bag after nextFromBag(bag, () => 0.5), where bag is ['T', 'S', 'Z']",
          () => {
            const before = [...bag]
            nextFromBag(before, () => 0.5)
            return before
          },
          describeBag(bag),
          describeBag,
        ),
      ]
    },
  },
]
