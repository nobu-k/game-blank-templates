import { onBoard } from '../../src/games/dotsandboxes/geometry.ts'
import {
  boxesBeside,
  countSides,
  draw,
  drawLines,
  drawOwners,
  gameFrom,
  hasLine,
  ownersFrom,
} from '../../src/games/dotsandboxes/testBoards.ts'
import type {
  Box,
  GameState,
  Line,
  Owners,
  Scores,
} from '../../src/games/dotsandboxes/types.ts'
import { check as baseCheck } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/dotsandboxes/game.ts')

/**
 * A check that can show the board it's about, with one line or box marked,
 * and whose turn it is.
 */
function check<T>(
  call: string,
  run: () => T,
  expected: string,
  describe: (result: T) => string = String,
  game?: GameState,
  marked: { line?: Line; box?: Box; turn?: boolean } = {},
): Check {
  if (!game) return baseCheck(call, run, expected, describe)
  const label = marked.line
    ? 'board (the line is marked ═══ or ║)'
    : marked.box
      ? 'board (the box is marked ?)'
      : 'board'
  const context = [{ label, text: draw(game, marked) }]
  if (marked.turn) context.push({ label: 'whose turn', text: `'${game.turn}'` })
  return baseCheck(call, run, expected, describe, context)
}

/** A copy, so that a step that changes its arguments can't spoil other checks. */
const copy = (game: GameState) => gameFrom(draw(game), game.turn)

const across = (col: number, row: number): Line => ({ dir: 'across', col, row })
const down = (col: number, row: number): Line => ({ dir: 'down', col, row })

/** Lines and boxes written as in the code. */
const describeLine = (line: Line | undefined) =>
  line && typeof line === 'object'
    ? `{ dir: '${line.dir}', col: ${line.col}, row: ${line.row} }`
    : String(line)

const describeBox = (box: Box) =>
  box && typeof box === 'object'
    ? `{ col: ${box.col}, row: ${box.row} }`
    : String(box)

/** One box per line, sorted, because their order doesn't matter. */
const describeBoxes = (boxes: readonly Box[]) =>
  Array.isArray(boxes)
    ? boxes.map(describeBox).sort().join('\n') || 'an empty list'
    : String(boxes)

const describeGame = (game: GameState) =>
  game && typeof game === 'object'
    ? `${draw(game)}\nturn: '${game.turn}'`
    : String(game)

const describeScores = (result: Scores) =>
  result && typeof result === 'object'
    ? `{ blue: ${result.blue}, red: ${result.red} }`
    : String(result)

/** What kind of line the computer picked, since more than one may be right. */
const describeChoice = (game: GameState) => (line: Line | undefined) => {
  if (line === undefined || line === null) return String(line)
  if (typeof line !== 'object' || !onBoard(line, game.size)) {
    return `${describeLine(line)}, which is not on the board`
  }
  if (hasLine(game.lines, line)) {
    return `${describeLine(line)}, which is drawn already`
  }
  const sides = boxesBeside(line, game.size).map((box) =>
    countSides(game.lines, box),
  )
  if (sides.includes(3)) return 'a line that takes a box'
  if (sides.includes(2)) return 'a line that draws the third side of a box'
  return 'a safe line'
}

const fresh = gameFrom(`
  ·   ·   ·   ·

  ·   ·   ·   ·

  ·   ·   ·   ·

  ·   ·   ·   ·
`)

// Boxes with 3, 2 and 4 sides at the top; 1, 1 and 2 in the middle; 2, 0
// and 2 at the bottom.
const counting = gameFrom(`
  ·───·───·───·
  │       │ B │
  ·───·   ·───·
          │
  ·   ·   ·   ·
  │           │
  ·───·   ·───·
`)

// The middle line down completes both top boxes, the bottom left line the
// bottom left box.
const closing = gameFrom(`
  ·───·───·
  │       │
  ·───·───·
  │   │
  ·   ·   ·
`)

const scattered = gameFrom(`
  ·───·   ·
  │
  ·   ·───·

  ·   ·   ·
`)

const corner = gameFrom(`
  ·───·   ·
  │
  ·   ·   ·

  ·   ·───·
`)

const threeSides = gameFrom(`
  ·───·   ·
  │
  ·───·   ·

  ·   ·   ·
`)

const twoSides = gameFrom(`
  ·───·
  │
  ·   ·
`)

const oneBox = gameFrom(`
  ·───·
  │   │
  ·───·
`)

const full = gameFrom(`
  ·───·───·
  │ B │ R │
  ·───·───·
  │ B │ B │
  ·───·───·
`)

const lastLine = gameFrom(`
  ·───·───·
  │ B │ R │
  ·───·───·
  │ B │   │
  ·───·   ·
`)

const fullThree = gameFrom(`
  ·───·───·───·
  │ R │ R │ B │
  ·───·───·───·
  │ B │ R │ B │
  ·───·───·───·
  │ R │ R │ B │
  ·───·───·───·
`)

const offer = gameFrom(
  `
  ·───·   ·
  │   │
  ·   ·   ·

  ·   ·   ·
`,
  'red',
)

const twoOffers = gameFrom(
  `
  ·───·   ·───·
  │   │   │   │
  ·   ·   ·   ·

  ·   ·   ·   ·

  ·   ·   ·   ·
`,
  'red',
)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'nearestLine',
    file: 'step01-nearestLine.ts',
    goal: 'Find the line closest to the pointer.',
    hint: 'Math.floor(1.7) is 1, Math.round(1.7) is 2, and Math.abs(-0.3) is 0.3. Make both lines first, then compare how far away they are with <=.',
    tryIt:
      'Point at the board: the line closest to the pointer lights up, and a click draws it. On a phone, tap a line and then tap it again. The computer can’t find a line to answer with yet, so choose 2 players and draw for both.',
    checks: ({ nearestLine }) => {
      const near = (x: number, y: number, expected: Line) =>
        check(
          `nearestLine({ x: ${x}, y: ${y} })`,
          () => nearestLine({ x, y }),
          describeLine(expected),
          describeLine,
        )
      return [
        near(0.5, 0.1, across(0, 0)),
        near(1.5, 1.3, across(1, 1)),
        near(0.9, 1.5, down(1, 1)),
        near(2.95, 2.4, down(3, 2)),
        near(0.2, 0.3, down(0, 0)),
      ]
    },
  },
  {
    name: 'allLines',
    file: 'step02-allLines.ts',
    goal: 'List every line of a board.',
    hint: 'One pair of loops for the lines across: for (let row = 0; row <= size; row++) goes over every row of dots, and a loop inside it over the columns. Then another pair for the lines down. Mind < and <=.',
    tryIt:
      'Faint guides show where each line can go, and with 1 player the computer answers each of your lines. Sometimes it seems to skip its turn: it drew a line that was there already. You can do that too.',
    checks: ({ allLines }) =>
      [oneBox, full, fullThree].map(({ size }) =>
        check(
          `allLines(${size})`,
          () => allLines(size),
          drawLines([oneBox, full, fullThree][size - 1].lines, size),
          (lines) => drawLines(lines, size),
        ),
      ),
  },
  {
    name: 'isDrawn',
    file: 'step03-isDrawn.ts',
    goal: 'Find out whether a line is drawn already.',
    hint: 'lines.some((drawn) => …) is true as soon as your test is true for one of the lines. Compare drawn.dir with line.dir, and the same for col and row, and join the three tests with &&.',
    tryIt:
      'A line can only be drawn once now. Lines that are there don’t light up when you point at them, and the computer always draws a new one.',
    checks: ({ isDrawn }) => {
      const is = (line: Line, expected: boolean) =>
        check(
          `isDrawn(lines, ${describeLine(line)})`,
          () => isDrawn(scattered.lines, line),
          String(expected),
          String,
          scattered,
        )
      return [
        is(across(0, 0), true),
        is(across(1, 1), true),
        is(down(1, 1), false),
        is(across(0, 1), false),
        check(
          `isDrawn([], ${describeLine(down(0, 0))})`,
          () => isDrawn([], down(0, 0)),
          'false',
        ),
      ]
    },
  },
  {
    name: 'sidesDrawn',
    file: 'step04-sidesDrawn.ts',
    goal: 'Count how many sides of a box are drawn.',
    hint: 'Put the four sides in a list. list.filter((side) => isDrawn(lines, side)) keeps the ones that are drawn, and .length counts them.',
    tryIt:
      'Draw three sides of a box: it lights up, because whoever draws the fourth side gets it. Nobody can take boxes yet, though.',
    checks: ({ sidesDrawn }) => {
      const count = (box: Box, expected: number) =>
        check(
          `sidesDrawn(lines, ${describeBox(box)})`,
          () => sidesDrawn(counting.lines, box),
          String(expected),
          String,
          counting,
          { box },
        )
      return [
        count({ col: 0, row: 0 }, 3),
        count({ col: 2, row: 0 }, 4),
        count({ col: 2, row: 1 }, 2),
        count({ col: 0, row: 1 }, 1),
        count({ col: 1, row: 2 }, 0),
      ]
    },
  },
  {
    name: 'boxesOf',
    file: 'step05-boxesOf.ts',
    goal: 'Find the one or two boxes next to a line.',
    hint: 'Make a list of the two boxes, with an if on line.dir. Then filter it: keep a box if its col and row are both 0 or more, and less than size.',
    tryIt:
      'Point at a line: the boxes on both sides of it show your mark faintly, as if the line would take them. That isn’t right for most lines yet. The next step fixes it.',
    checks: ({ boxesOf }) => {
      const find = (line: Line, expected: Box[]) =>
        check(
          `boxesOf(${describeLine(line)}, 3)`,
          () => boxesOf(line, 3),
          describeBoxes(expected),
          describeBoxes,
          fresh,
          { line },
        )
      return [
        find(across(1, 1), [
          { col: 1, row: 0 },
          { col: 1, row: 1 },
        ]),
        find(down(1, 2), [
          { col: 0, row: 2 },
          { col: 1, row: 2 },
        ]),
        find(across(2, 0), [{ col: 2, row: 0 }]),
        find(down(3, 1), [{ col: 2, row: 1 }]),
        find(across(0, 3), [{ col: 0, row: 2 }]),
      ]
    },
  },
  {
    name: 'completedBy',
    file: 'step06-completedBy.ts',
    goal: 'Find the boxes that a line completes.',
    hint: 'boxesOf(line, size).filter(…) keeps the boxes for which your test is true. The test is whether sidesDrawn(lines, box) is 3.',
    tryIt:
      'Now your faint mark only shows when the line you point at completes a box. Draw that line: the box stays empty for now.',
    checks: ({ completedBy }) => {
      const find = (line: Line, expected: Box[]) =>
        check(
          `completedBy(lines, ${describeLine(line)}, 2)`,
          () => completedBy(closing.lines, line, 2),
          describeBoxes(expected),
          describeBoxes,
          closing,
          { line },
        )
      return [
        find(down(1, 0), [
          { col: 0, row: 0 },
          { col: 1, row: 0 },
        ]),
        find(across(0, 2), [{ col: 0, row: 1 }]),
        find(down(2, 1), []),
        find(across(1, 2), []),
      ]
    },
  },
  {
    name: 'drawLine',
    file: 'step07-drawLine.ts',
    goal: 'Draw a line, give its player the boxes it completes, and pass the turn on if there are none.',
    hint: 'completedBy gives you a list of boxes, and for (const box of boxes) { … } runs your code for each of them. boxes.length > 0 tells you whether the player draws again.',
    tryIt:
      'Complete a box: it gets your color and mark, and you draw again. The computer takes boxes too, when it happens to complete one.',
    checks: ({ drawLine }) => {
      const after = (game: GameState, line: Line, expected: GameState) =>
        check(
          `drawLine(state, ${describeLine(line)})`,
          () => drawLine(copy(game), line),
          describeGame(expected),
          describeGame,
          game,
          { line, turn: true },
        )
      const redCloses = { ...closing, turn: 'red' as const }
      const redCounts = { ...counting, turn: 'red' as const }
      return [
        after(
          closing,
          down(2, 1),
          gameFrom(
            `
            ·───·───·
            │       │
            ·───·───·
            │   │   │
            ·   ·   ·`,
            'red',
          ),
        ),
        after(
          closing,
          down(1, 0),
          gameFrom(
            `
            ·───·───·
            │ B │ B │
            ·───·───·
            │   │
            ·   ·   ·`,
            'blue',
          ),
        ),
        after(
          redCloses,
          across(0, 2),
          gameFrom(
            `
            ·───·───·
            │       │
            ·───·───·
            │ R │
            ·───·   ·`,
            'red',
          ),
        ),
        after(
          redCounts,
          down(1, 0),
          gameFrom(
            `
            ·───·───·───·
            │ R │   │ B │
            ·───·   ·───·
                    │
            ·   ·   ·   ·
            │           │
            ·───·   ·───·`,
            'red',
          ),
        ),
        check(
          `state after drawLine(state, ${describeLine(down(1, 0))})`,
          () => {
            const game = copy(closing)
            drawLine(game, down(1, 0))
            return game
          },
          describeGame(closing),
          describeGame,
          closing,
          { line: down(1, 0), turn: true },
        ),
      ]
    },
  },
  {
    name: 'scores',
    file: 'step08-scores.ts',
    goal: 'Count the boxes of each player.',
    hint: 'owners.flat() puts all the rows together in one list. Then filter and length count how many of them are \'blue\', and the same for \'red\'.',
    tryIt: 'The numbers at the top count everyone’s boxes as you play.',
    checks: ({ scores }) => {
      const count = (owners: Owners, expected: Scores) =>
        baseCheck(
          'scores(owners)',
          () => scores(owners),
          describeScores(expected),
          describeScores,
          [{ label: 'owners (B is blue, R is red)', text: drawOwners(owners) }],
        )
      return [
        count(ownersFrom('B R . / B . . / . . R'), { blue: 2, red: 2 }),
        count(ownersFrom('B B / R B'), { blue: 3, red: 1 }),
        count(ownersFrom('R R R R / B R . B / R B B . / . R B R'), {
          blue: 5,
          red: 8,
        }),
        count(ownersFrom('. . . / . . . / . . .'), { blue: 0, red: 0 }),
      ]
    },
  },
  {
    name: 'isOver',
    file: 'step09-isOver.ts',
    goal: 'Tell whether every line is drawn.',
    hint: 'Compare how many lines are drawn, state.lines.length, with how many lines the board has: allLines(state.size).length.',
    tryIt:
      'Draw the last line: the game ends and says who won. Then play again!',
    checks: ({ isOver }) =>
      (
        [
          [full, true],
          [lastLine, false],
          [fullThree, true],
          [fresh, false],
        ] as const
      ).map(([game, expected]) =>
        check(
          'isOver(state)',
          () => isOver(game),
          String(expected),
          String,
          game,
        ),
      ),
  },
  {
    name: 'safeLines',
    file: 'step10-safeLines.ts',
    goal: 'List the free lines that don’t draw the third side of a box.',
    hint: 'Start from allLines(size) and filter it. For the boxes, boxesOf(line, size).every((box) => …) is true when your test is true for every box next to the line.',
    tryIt:
      'On Medium, the computer stops drawing third sides, so it no longer hands you boxes. But it ignores the boxes you leave open, too.',
    checks: ({ safeLines }) => {
      const find = (game: GameState, expected: string) =>
        check(
          `safeLines(lines, ${game.size})`,
          () => safeLines(game.lines, game.size),
          drawLines(gameFrom(expected).lines, game.size),
          (lines) => drawLines(lines, game.size),
          game,
        )
      return [
        find(
          corner,
          `
          ·   ·───·
                  │
          ·   ·───·
          │   │   │
          ·───·   ·`,
        ),
        find(
          threeSides,
          `
          ·   ·───·
                  │
          ·   ·───·
          │   │   │
          ·───·───·`,
        ),
        find(gameFrom('·   ·\n\n·   ·'), '·───·\n│   │\n·───·'),
        find(twoSides, '·   ·\n\n·   ·'),
      ]
    },
  },
  {
    name: 'chooseLine',
    file: 'step11-chooseLine.ts',
    goal: 'Make the computer take every box it can.',
    hint: 'free.filter((line) => completedBy(lines, line, size).length > 0) gives the lines that take a box. Then pick from that list if it isn’t empty, else from safe, else from free.',
    tryIt:
      'Medium takes every box you leave open now, and plays safe otherwise. Can you still beat it? Near the end, when every line gives something away, give away as few boxes as you can.',
    checks: ({ chooseLine }) => {
      const choose = (game: GameState, random: number, expected: string) =>
        check(
          `chooseLine(state, () => ${random})`,
          () => chooseLine(game, () => random),
          expected,
          describeChoice(game),
          game,
        )
      const take = describeLine(across(0, 1))
      return [
        check(
          'chooseLine(state, () => 0)',
          () => chooseLine(offer, () => 0),
          take,
          describeLine,
          offer,
        ),
        check(
          'chooseLine(state, () => 0.99)',
          () => chooseLine(offer, () => 0.99),
          take,
          describeLine,
          offer,
        ),
        choose(twoOffers, 0.5, 'a line that takes a box'),
        choose(corner, 0.5, 'a safe line'),
        choose(twoSides, 0.5, 'a line that draws the third side of a box'),
        choose(full, 0, 'undefined'),
      ]
    },
  },
]
