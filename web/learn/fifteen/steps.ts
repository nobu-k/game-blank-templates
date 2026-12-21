import {
  draw,
  isComplete,
  isSolvable,
  puzzleFrom,
} from '../../src/games/fifteen/testPuzzles.ts'
import type { Cell, Direction, Tiles } from '../../src/games/fifteen/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/fifteen/game.ts')

const sizeOf = (tiles: Tiles) => Math.round(Math.sqrt(tiles.length))

/** The places of a puzzle, numbered the way the list counts them. */
const indexes = (size: number) =>
  Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) =>
      String(row * size + col).padStart(String(size * size - 1).length),
    ).join(' '),
  ).join('\n')

/** Context for a check: the puzzle, and the list or the indexes. */
const showList = (tiles: Tiles): Check['context'] => [
  { label: 'tiles', text: `[${tiles.join(', ')}]` },
  { label: 'the puzzle (. is the gap)', text: draw(tiles, sizeOf(tiles)) },
]
const showPlaces = (tiles: Tiles): Check['context'] => [
  { label: 'the puzzle (. is the gap)', text: draw(tiles, sizeOf(tiles)) },
  { label: 'the indexes', text: indexes(sizeOf(tiles)) },
]

const describeCell = ({ row, col }: Cell) => `{ row: ${row}, col: ${col} }`

const describeTiles = (size: number) => (result: Tiles) =>
  Array.isArray(result) ? draw(result, size) : String(result)

const solved = puzzleFrom(`
   1  2  3  4
   5  6  7  8
   9 10 11 12
  13 14 15  .
`)

const solvedSmall = puzzleFrom(`
  1 2 3
  4 5 6
  7 8 .
`)

/** The gap is at index 5, in row 1 and column 1. */
const mixed = puzzleFrom(`
   5  1  3  4
   2  .  7  8
   9  6 10 12
  13 14 11 15
`)

/** The gap is at index 4, the start of row 1. */
const gapLeft = puzzleFrom(`
   1  2  3  4
   .  5  6  7
   8  9 10 11
  12 13 14 15
`)

/** The gap is at index 9, in row 2 and column 1. */
const lines = puzzleFrom(`
   2  6  3  4
   1  5  7  8
   9  . 10 11
  13 14 15 12
`)

const gapFirst = puzzleFrom(`
   .  1  2  3
   4  5  6  7
   8  9 10 11
  12 13 14 15
`)

const almost = puzzleFrom(`
   1  2  3  4
   5  6  7  8
   9 10 11 12
  13 15 14  .
`)

/** Always the same series of numbers from 0 up to 1, so checks can repeat. */
function fixedRandom(): () => number {
  let seed = 2024
  return () => {
    seed = (seed * 16807) % 2147483647
    return (seed - 1) / 2147483646
  }
}

/** What one shuffle did to the solved puzzle. */
function describeShuffle(result: Tiles): string {
  if (!Array.isArray(result) || result.length !== solved.length) {
    return String(result)
  }
  if (!isComplete(result)) {
    return `tiles went missing or doubled:\n${draw(result, 4)}`
  }
  const changed = result.flatMap((tile, index) =>
    tile === solved[index] ? [] : [index],
  )
  if (changed.length === 0) return 'the same puzzle, unchanged'
  if (changed.length > 2) {
    return `${changed.length - 1} tiles moved:\n${draw(result, 4)}`
  }
  const [a, b] = changed
  const steps =
    Math.abs(Math.floor(a / 4) - Math.floor(b / 4)) + Math.abs((a % 4) - (b % 4))
  return steps === 1
    ? 'one tile slid into the gap'
    : 'one tile jumped into the gap from further away'
}

const shuffledWell = 'a puzzle that can be solved, with most tiles out of place'

function describeShuffled(result: Tiles): string {
  if (!Array.isArray(result) || !isComplete(result)) {
    return describeShuffle(result)
  }
  if (!isSolvable(result, 4)) {
    return `a puzzle that can’t be solved:\n${draw(result, 4)}`
  }
  const outOfPlace = result.filter(
    (tile, index) => tile !== 0 && tile !== solved[index],
  ).length
  return outOfPlace >= 8
    ? shuffledWell
    : `only ${outOfPlace} tiles out of place:\n${draw(result, 4)}`
}

const arrows = {
  left: { row: 0, col: -1 },
  right: { row: 0, col: 1 },
  up: { row: -1, col: 0 },
  down: { row: 1, col: 0 },
} satisfies Record<string, Direction>

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'cellOf',
    file: 'step01-cellOf.ts',
    goal: 'Work out the row and column of a place in the list.',
    hint: 'Divide index by size and round down with Math.floor to get the row. The % operator gives what is left over after dividing: 6 % 4 is 2, and that is the column.',
    tryIt:
      'The tiles sit in rows of four, and 3 × 3 gives rows of three. Tile 1 is still missing: that’s the next step.',
    checks: ({ cellOf }) =>
      (
        [
          [0, 4, { row: 0, col: 0 }],
          [6, 4, { row: 1, col: 2 }],
          [3, 4, { row: 0, col: 3 }],
          [15, 4, { row: 3, col: 3 }],
          [5, 3, { row: 1, col: 2 }],
        ] as const
      ).map(([index, size, expected]) =>
        check(
          `cellOf(${index}, ${size})`,
          () => cellOf(index, size),
          describeCell(expected),
          describeCell,
          [{ label: `the indexes of a ${size} × ${size} puzzle`, text: indexes(size) }],
        ),
      ),
  },
  {
    name: 'findGap',
    file: 'step02-findGap.ts',
    goal: 'Find the index of the gap.',
    hint: 'tiles.indexOf(0) gives the index of the first 0 in the list. A for loop that returns index as soon as tiles[index] === 0 works too.',
    tryIt:
      'Tile 1 is back, and the gap is in the bottom right corner, where it belongs.',
    checks: ({ findGap }) =>
      (
        [
          [solved, 'the solved 15 Puzzle', 15],
          [mixed, 'the gap in row 1', 5],
          [solvedSmall, 'the solved 8 Puzzle', 8],
          [gapFirst, 'the gap first', 0],
        ] as const
      ).map(([tiles, note, expected]) =>
        check(
          `findGap(tiles), ${note}`,
          () => findGap(tiles),
          String(expected),
          String,
          showList(tiles),
        ),
      ),
  },
  {
    name: 'slide',
    file: 'step03-slide.ts',
    goal: 'Swap a tile with the gap.',
    hint: 'const result = [...tiles] makes a copy. Put the tile at index into the place of the gap, put a 0 where the tile was, and return result.',
    tryIt:
      'Click any tile: it jumps into the gap, even from the other side of the board. Moves counts every one.',
    checks: ({ slide }) => {
      const middle = puzzleFrom('1 2 3\n4 . 5\n6 7 8')
      return [
        check(
          'slide(tiles, 14)',
          () => slide(solved, 14),
          draw(puzzleFrom('1 2 3 4 5 6 7 8 9 10 11 12 13 14 . 15'), 4),
          describeTiles(4),
          showList(solved),
        ),
        check(
          'slide(tiles, 11)',
          () => slide(solved, 11),
          draw(puzzleFrom('1 2 3 4 5 6 7 8 9 10 11 . 13 14 15 12'), 4),
          describeTiles(4),
          showList(solved),
        ),
        check(
          'slide(tiles, 1)',
          () => slide(middle, 1),
          draw(puzzleFrom('1 . 3 4 2 5 6 7 8'), 3),
          describeTiles(3),
          showList(middle),
        ),
        check(
          'tiles after slide(tiles, 14)',
          () => {
            const tiles = [...solved]
            slide(tiles, 14)
            return tiles
          },
          draw(solved, 4),
          describeTiles(4),
        ),
      ]
    },
  },
  {
    name: 'canSlide',
    file: 'step04-canSlide.ts',
    goal: 'Let only the tiles right next to the gap slide.',
    hint: 'Two places are next to each other when they are in the same row and their columns differ by 1, or in the same column and their rows differ by 1. Math.abs(a - b) is the difference between a and b, whichever is bigger.',
    tryIt:
      'Only the tiles next to the gap can move now. Move the mouse over them: they light up.',
    checks: ({ canSlide }) => {
      const on = (tiles: Tiles, index: number, note: string, expected: boolean) =>
        check(
          `canSlide(tiles, ${index}, 4), ${note}`,
          () => canSlide(tiles, index, 4),
          String(expected),
          String,
          showPlaces(tiles),
        )
      return [
        on(mixed, 1, 'above the gap', true),
        on(mixed, 6, 'right of the gap', true),
        on(mixed, 10, 'diagonally below the gap', false),
        on(mixed, 13, 'two below the gap', false),
        on(gapLeft, 3, 'at the end of the row above the gap', false),
      ]
    },
  },
  {
    name: 'formatTime',
    file: 'step05-formatTime.ts',
    goal: 'Show the time in minutes and seconds.',
    hint: 'Math.floor(seconds / 60) is the minutes, and seconds % 60 the seconds left over. String(n).padStart(2, "0") puts a 0 in front of a number with only one digit.',
    tryIt: 'Make a move and watch Time: it counts 0:58, 0:59, 1:00.',
    checks: ({ formatTime }) =>
      (
        [
          [0, '0:00'],
          [9, '0:09'],
          [75, '1:15'],
          [600, '10:00'],
        ] as const
      ).map(([seconds, expected]) =>
        check(`formatTime(${seconds})`, () => formatTime(seconds), expected),
      ),
  },
  {
    name: 'isSolved',
    file: 'step06-isSolved.ts',
    goal: 'Find out whether the tiles are in order.',
    hint: 'Loop over every index except the last one, and return false as soon as tiles[index] isn’t index + 1. After the loop, return true. Why doesn’t the gap need a check of its own?',
    tryIt:
      'Slide a tile out of place and back again: the puzzle notices that it’s solved, and the timer stops.',
    checks: ({ isSolved }) =>
      (
        [
          [solved, 'the solved 15 Puzzle', true],
          [solvedSmall, 'the solved 8 Puzzle', true],
          [gapFirst, 'the gap first', false],
          [almost, '14 and 15 swapped', false],
        ] as const
      ).map(([tiles, note, expected]) =>
        check(
          `isSolved(tiles), ${note}`,
          () => isSolved(tiles),
          String(expected),
          String,
          showList(tiles),
        ),
      ),
  },
  {
    name: 'shuffle',
    file: 'step07-shuffle.ts',
    goal: 'Mix up the puzzle with random slides.',
    hint: 'Inside the repeat loop, start with const choices = [] and push every index for which canSlide(result, index, size) is true. Then choices[Math.floor(random() * choices.length)] is your random pick.',
    tryIt:
      'New game shuffles the tiles: now it’s a real puzzle. Try the 8 Puzzle first. Your fewest moves show up as Best.',
    checks: ({ shuffle }) => {
      const context = showList(solved)
      return [
        check(
          'shuffle(tiles, 0, 4)',
          () => shuffle(solved, 0, 4),
          draw(solved, 4),
          describeTiles(4),
          context,
        ),
        check(
          'shuffle(tiles, 1, 4, () => 0)',
          () => shuffle(solved, 1, 4, () => 0),
          'one tile slid into the gap',
          describeShuffle,
          context,
        ),
        check(
          'shuffle(tiles, 1, 4, () => 0.99)',
          () =>
            [
              shuffle(solved, 1, 4, () => 0),
              shuffle(solved, 1, 4, () => 0.99),
            ] as const,
          'one tile slid into the gap, another one than with () => 0',
          ([first, second]) => {
            const what = describeShuffle(second)
            if (what !== 'one tile slid into the gap') return what
            return String(first) === String(second)
              ? `${what}, the same one as with () => 0`
              : `${what}, another one than with () => 0`
          },
          context,
        ),
        check(
          'shuffle(tiles, 200, 4, random)',
          () => shuffle(solved, 200, 4, fixedRandom()),
          shuffledWell,
          describeShuffled,
          context,
        ),
        check(
          'tiles after shuffle(tiles, 200, 4, random)',
          () => {
            const tiles = [...solved]
            shuffle(tiles, 200, 4, fixedRandom())
            return tiles
          },
          draw(solved, 4),
          describeTiles(4),
        ),
      ]
    },
  },
  {
    name: 'tileForArrow',
    file: 'step08-tileForArrow.ts',
    goal: 'Find the tile that an arrow key slides into the gap.',
    hint: 'Get the gap’s row and column with cellOf(findGap(tiles), size), and subtract direction.row and direction.col. If both are from 0 to size - 1, turn them back into an index: row * size + col.',
    tryIt:
      'Click the board, then play with the arrow keys: each one slides a tile that way.',
    checks: ({ tileForArrow }) => {
      const press = (
        tiles: Tiles,
        name: keyof typeof arrows,
        expected: number,
      ) => {
        const { row, col } = arrows[name]
        const size = sizeOf(tiles)
        return check(
          `tileForArrow(tiles, { row: ${row}, col: ${col} }, ${size}), the ${name} arrow`,
          () => tileForArrow(tiles, arrows[name], size),
          String(expected),
          String,
          showPlaces(tiles),
        )
      }
      return [
        press(mixed, 'left', 6),
        press(mixed, 'up', 9),
        press(gapLeft, 'right', -1),
        press(puzzleFrom('1 . 2\n3 4 5\n6 7 8'), 'down', -1),
        press(puzzleFrom('1 2 .\n3 4 5\n6 7 8'), 'left', -1),
      ]
    },
  },
  {
    name: 'slideLine',
    file: 'step09-slideLine.ts',
    goal: 'Slide every tile between the clicked one and the gap.',
    hint: 'One of gap.row - tile.row and gap.col - tile.col is 0, so Math.abs(gap.row - tile.row) + Math.abs(gap.col - tile.col) is the number of tiles that move. In a for loop, write result = slide(result, tileForArrow(result, direction, size)).',
    tryIt:
      'Click a tile further along the gap’s row or column: the whole line slides at once.',
    checks: ({ slideLine }) => {
      const click = (index: number, note: string, expected: string) =>
        check(
          `slideLine(tiles, ${index}, 4), ${note}`,
          () => slideLine(lines, index, 4),
          draw(puzzleFrom(expected), 4),
          describeTiles(4),
          showPlaces(lines),
        )
      return [
        click(11, 'two right of the gap', '2 6 3 4 1 5 7 8 9 10 11 . 13 14 15 12'),
        click(1, 'two above the gap', '2 . 3 4 1 6 7 8 9 5 10 11 13 14 15 12'),
        click(8, 'next to the gap', '2 6 3 4 1 5 7 8 . 9 10 11 13 14 15 12'),
        click(0, 'not in line with the gap', '2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12'),
        click(9, 'the gap itself', '2 6 3 4 1 5 7 8 9 . 10 11 13 14 15 12'),
      ]
    },
  },
]
