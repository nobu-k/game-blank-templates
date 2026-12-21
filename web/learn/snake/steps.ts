import { COLS, ROWS } from '../../src/games/snake/types.ts'
import type { Cell, Direction, Snake } from '../../src/games/snake/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/snake/game.ts')

const describeCell = (cell: Cell | undefined) =>
  cell ? `{ col: ${cell.col}, row: ${cell.row} }` : 'undefined'

/** One cell per line, head first, because the order matters. */
const describeSnake = (snake: Snake) =>
  snake.length === 0
    ? 'an empty list'
    : [
        ...snake.map(describeCell),
        `(${snake.length} ${snake.length === 1 ? 'cell' : 'cells'}, ` +
          'head first)',
      ].join('\n')

const describeDirection = (direction: Direction) => `'${direction}'`

/**
 * Draws the part of the board around the snake, with numbered columns and
 * rows. H is the head, o the body, * the food, and X a head on its own body.
 * Only for cells on the board.
 */
function draw(snake: Snake, food?: Cell): string {
  const marks = new Map<string, string>()
  const key = ({ col, row }: Cell) => `${col},${row}`
  snake.slice(1).forEach((part) => marks.set(key(part), 'o'))
  if (food) marks.set(key(food), '*')
  marks.set(key(snake[0]), marks.get(key(snake[0])) === 'o' ? 'X' : 'H')

  const cells = food ? [...snake, food] : snake
  const cols = cells.map((cell) => cell.col)
  const rows = cells.map((cell) => cell.row)
  const range = (from: number, to: number) =>
    Array.from({ length: to - from + 1 }, (_, i) => from + i)
  const colNumbers = range(
    Math.max(Math.min(...cols) - 1, 0),
    Math.min(Math.max(...cols) + 1, COLS - 1),
  )
  const pad = (text: string | number) => String(text).padStart(3)

  return [
    `col   ${colNumbers.map(pad).join('')}`,
    ...range(
      Math.max(Math.min(...rows) - 1, 0),
      Math.min(Math.max(...rows) + 1, ROWS - 1),
    ).map(
      (row) =>
        `row${pad(row)}${colNumbers
          .map((col) => pad(marks.get(key({ col, row })) ?? '.'))
          .join('')}`,
    ),
  ].join('\n')
}

/** What a check about a snake shows: the snake as a list, and on the board. */
function about(snake: Snake, food?: Cell): Check['context'] {
  return [
    { label: 'snake', text: describeSnake(snake) },
    ...(food ? [{ label: 'food', text: describeCell(food) }] : []),
    {
      label: food
        ? 'on the board (H is the head, o the body, * the food)'
        : 'on the board (H is the head, o the body)',
      text: draw(snake, food),
    },
  ]
}

const straight: Snake = [
  { col: 5, row: 7 },
  { col: 4, row: 7 },
  { col: 3, row: 7 },
]

/** Going up, about to turn. */
const bent: Snake = [
  { col: 2, row: 1 },
  { col: 2, row: 2 },
  { col: 1, row: 2 },
  { col: 0, row: 2 },
]

/** Every cell of the board, row by row, every other row backwards. */
const fullBoard: Snake = Array.from({ length: ROWS }, (_, row) =>
  Array.from({ length: COLS }, (_, i) => ({
    col: row % 2 ? COLS - 1 - i : i,
    row,
  })),
)
  .flat()
  .reverse()

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'nextCell',
    file: 'step01-nextCell.ts',
    goal: 'Find the cell next to a cell, in one of four directions.',
    hint: 'Write one if for each direction, such as if (direction === \'up\'), and return a new object from each: { col: cell.col, row: cell.row - 1 } is the cell above.',
    tryIt:
      'Press an arrow key: the snake sets off to the right! But it leaves a trail behind, and it runs off the board. Press New game to watch it again.',
    checks: ({ nextCell }) => {
      const next = (cell: Cell, direction: Direction, expected: Cell) =>
        check(
          `nextCell(${describeCell(cell)}, '${direction}')`,
          () => nextCell(cell, direction),
          describeCell(expected),
          describeCell,
        )
      return [
        next({ col: 5, row: 7 }, 'right', { col: 6, row: 7 }),
        next({ col: 5, row: 7 }, 'up', { col: 5, row: 6 }),
        next({ col: 5, row: 7 }, 'down', { col: 5, row: 8 }),
        next({ col: 0, row: 3 }, 'left', { col: -1, row: 3 }),
        check(
          "cell after nextCell(cell, 'up'), where cell is { col: 5, row: 7 }",
          () => {
            const cell = { col: 5, row: 7 }
            nextCell(cell, 'up')
            return cell
          },
          describeCell({ col: 5, row: 7 }),
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'moveSnake',
    file: 'step02-moveSnake.ts',
    goal: 'Move the snake one cell: a new head in front, and no tail.',
    hint: 'snake.slice(0, -1) is a new list with every cell but the last. Spread that after the new head instead of the whole snake.',
    tryIt:
      'Press an arrow key: the snake slithers along, without a trail. It still leaves the board, though, and it won’t turn yet.',
    checks: ({ moveSnake }) => {
      const move = (
        snake: Snake,
        direction: Direction,
        expected: Snake,
        where = '',
      ) =>
        check(
          `moveSnake(snake, '${direction}')${where}`,
          () => moveSnake(snake, direction),
          describeSnake(expected),
          describeSnake,
          about(snake),
        )
      return [
        move(straight, 'right', [
          { col: 6, row: 7 },
          { col: 5, row: 7 },
          { col: 4, row: 7 },
        ]),
        move(straight, 'up', [
          { col: 5, row: 6 },
          { col: 5, row: 7 },
          { col: 4, row: 7 },
        ]),
        move(
          bent,
          'right',
          [
            { col: 3, row: 1 },
            { col: 2, row: 1 },
            { col: 2, row: 2 },
            { col: 1, row: 2 },
          ],
          ', where the snake has a bend',
        ),
        move(
          [{ col: 0, row: 0 }],
          'down',
          [{ col: 0, row: 1 }],
          ', where the snake is one cell long',
        ),
        check(
          "snake after moveSnake(snake, 'right')",
          () => {
            const snake = [...straight]
            moveSnake(snake, 'right')
            return snake
          },
          describeSnake(straight),
          describeSnake,
          about(straight),
        ),
      ]
    },
  },
  {
    name: 'turn',
    file: 'step03-turn.ts',
    goal: 'Turn the way the player asks, but never back onto the snake itself.',
    hint: 'An object can look up the opposite of a direction: const opposite = { up: \'down\', down: \'up\', left: \'right\', right: \'left\' }. Then opposite[current] is the way back.',
    tryIt:
      'Steer with the arrow keys or W A S D. Going right, press left: nothing happens. Nothing stops you at the walls yet.',
    checks: ({ turn }) =>
      (
        [
          ['right', 'up', 'up'],
          ['right', 'down', 'down'],
          ['right', 'left', 'right'],
          ['up', 'down', 'up'],
          ['left', 'left', 'left'],
        ] as const
      ).map(([current, requested, expected]) =>
        check(
          `turn('${current}', '${requested}')`,
          () => turn(current, requested),
          describeDirection(expected),
          describeDirection,
        ),
      ),
  },
  {
    name: 'hitsWall',
    file: 'step04-hitsWall.ts',
    goal: 'Find out whether a cell is off the board.',
    hint: '|| means “or”. A cell is off the board if its col is less than 0, or its col is COLS or more, or the same for its row and ROWS.',
    tryIt: 'Steer into a wall: the game is over. Press Enter or New game to play again.',
    checks: ({ hitsWall }) => {
      const corners = [
        { col: 0, row: 0 },
        { col: COLS - 1, row: 0 },
        { col: 0, row: ROWS - 1 },
        { col: COLS - 1, row: ROWS - 1 },
      ]
      const hits = (cell: Cell, where: string) =>
        check(
          `hitsWall(${describeCell(cell)}), ${where}`,
          () => hitsWall(cell),
          'true',
        )
      return [
        check(
          `hitsWall for each corner of the board: ${corners.map(describeCell).join(', ')}`,
          () => corners.map((cell) => hitsWall(cell)),
          'false, false, false, false',
          (results) => results.join(', '),
        ),
        hits({ col: COLS, row: 7 }, 'right of the board'),
        hits({ col: 7, row: ROWS }, 'below the board'),
        hits({ col: -1, row: 7 }, 'left of the board'),
        hits({ col: 7, row: -1 }, 'above the board'),
      ]
    },
  },
  {
    name: 'sameCell',
    file: 'step05-sameCell.ts',
    goal: 'Find out whether two cells are the same.',
    hint: '&& means “and”. Compare a.col with b.col, and a.row with b.row.',
    tryIt:
      'Steer onto the apple: you score a point. The apple always comes back in the same place, though.',
    checks: ({ sameCell }) =>
      (
        [
          [{ col: 3, row: 4 }, { col: 3, row: 4 }, 'true'],
          [{ col: 3, row: 4 }, { col: 4, row: 3 }, 'false'],
          [{ col: 3, row: 4 }, { col: 3, row: 5 }, 'false'],
          [{ col: 3, row: 4 }, { col: 2, row: 4 }, 'false'],
        ] as const
      ).map(([a, b, expected]) =>
        check(
          `sameCell(${describeCell(a)}, ${describeCell(b)})`,
          () => sameCell({ ...a }, { ...b }),
          expected,
        ),
      ),
  },
  {
    name: 'randomFreeCell',
    file: 'step06-randomFreeCell.ts',
    goal: 'Pick a random cell that the snake isn’t on.',
    hint: 'Two for loops, one inside the other: for (let row = 0; row < ROWS; row++) { for (let col = 0; col < COLS; col++) { … } }. snake.some((part) => sameCell(part, cell)) is true if any part of the snake is on cell.',
    tryIt: 'Eat an apple: the next one pops up somewhere else, never under the snake.',
    checks: ({ randomFreeCell }) => {
      const pick = (
        snake: Snake,
        random: number,
        expected: Cell,
        where: string,
      ) =>
        check(
          `randomFreeCell(snake, () => ${random}), where the snake is ${where}`,
          () => randomFreeCell(snake, () => random),
          describeCell(expected),
          describeCell,
          about(snake),
        )
      const topLeft: Snake = [
        { col: 0, row: 0 },
        { col: 1, row: 0 },
        { col: 2, row: 0 },
      ]
      const bottomRight: Snake = [
        { col: COLS - 1, row: ROWS - 1 },
        { col: COLS - 2, row: ROWS - 1 },
      ]
      return [
        pick(topLeft, 0, { col: 3, row: 0 }, 'in the top left corner'),
        pick(topLeft, 0.5, { col: 11, row: 7 }, 'in the top left corner'),
        pick(
          bottomRight,
          0.999,
          { col: COLS - 3, row: ROWS - 1 },
          'in the bottom right corner',
        ),
        check(
          'randomFreeCell(snake, () => 0.5), where the snake fills the board',
          () => randomFreeCell(fullBoard, () => 0.5),
          'undefined',
          describeCell,
        ),
      ]
    },
  },
  {
    name: 'moveOrGrow',
    file: 'step07-moveOrGrow.ts',
    goal: 'Move the snake, but keep its tail when it reaches the food.',
    hint: 'const head = nextCell(snake[0], direction) is where the head goes, and sameCell(head, food) tells you whether the food is there. [head, ...snake] is the snake with a new head and its tail still on.',
    tryIt:
      'Eat a few apples: the snake grows longer with each one. It can still slide right through itself.',
    checks: ({ moveOrGrow }) => {
      const move = (direction: Direction, food: Cell, expected: Snake) =>
        check(
          `moveOrGrow(snake, '${direction}', ${describeCell(food)})`,
          () => moveOrGrow(straight, direction, food),
          describeSnake(expected),
          describeSnake,
          about(straight, food),
        )
      return [
        move('right', { col: 6, row: 7 }, [
          { col: 6, row: 7 },
          ...straight,
        ]),
        move('up', { col: 6, row: 7 }, [
          { col: 5, row: 6 },
          { col: 5, row: 7 },
          { col: 4, row: 7 },
        ]),
        move('up', { col: 5, row: 6 }, [{ col: 5, row: 6 }, ...straight]),
        check(
          "snake after moveOrGrow(snake, 'right', { col: 6, row: 7 })",
          () => {
            const snake = [...straight]
            moveOrGrow(snake, 'right', { col: 6, row: 7 })
            return snake
          },
          describeSnake(straight),
          describeSnake,
          about(straight, { col: 6, row: 7 }),
        ),
      ]
    },
  },
  {
    name: 'hitsItself',
    file: 'step08-hitsItself.ts',
    goal: 'Find out whether the head is on another part of the snake.',
    hint: 'snake.slice(1) is every part but the head. Go through it with a for…of loop, or use .some((part) => …), and compare each part with snake[0] using sameCell.',
    tryIt:
      'Grow the snake to five or more, then run into your own body: the game is over.',
    checks: ({ hitsItself }) => {
      const bites = (snake: Snake, expected: boolean, where: string) =>
        check(
          `hitsItself(snake), where ${where}`,
          () => hitsItself(snake),
          String(expected),
          String,
          [
            { label: 'snake', text: describeSnake(snake) },
            {
              label:
                'on the board (H is the head, o the body, X the head on its body)',
              text: draw(snake),
            },
          ],
        )
      return [
        bites(straight, false, 'the snake is straight'),
        bites(
          [
            { col: 4, row: 6 },
            { col: 4, row: 5 },
            { col: 5, row: 5 },
            { col: 5, row: 6 },
          ],
          false,
          'the head is beside its tail',
        ),
        bites(
          [
            { col: 5, row: 6 },
            { col: 5, row: 5 },
            { col: 4, row: 5 },
            { col: 4, row: 6 },
            { col: 5, row: 6 },
            { col: 6, row: 6 },
          ],
          true,
          'the head is on its body',
        ),
        bites(
          [
            { col: 4, row: 6 },
            { col: 4, row: 5 },
            { col: 5, row: 5 },
            { col: 5, row: 6 },
            { col: 4, row: 6 },
          ],
          true,
          'the head is on its tail',
        ),
        bites([{ col: 2, row: 2 }], false, 'the snake is one cell long'),
      ]
    },
  },
  {
    name: 'speedFor',
    file: 'step09-speedFor.ts',
    goal: 'Make a longer snake go faster.',
    hint: 'length / 3 + 4 is the speed. Math.min(a, b) gives the smaller of two numbers, so Math.min(speed, 12) is never more than 12.',
    tryIt: 'Eat apples: the snake gets faster as it grows. How long can you make it?',
    checks: ({ speedFor }) =>
      [
        [3, 5],
        [12, 8],
        [24, 12],
        [50, 12],
      ].map(([length, speed]) =>
        check(`speedFor(${length})`, () => speedFor(length), String(speed)),
      ),
  },
]
