import { randomFrom } from '../../src/games/seabattle/random.ts'
import {
  cellsOf,
  drawGrid,
  drawSea,
  fleetProblems,
  KEY,
  ship,
} from '../../src/games/seabattle/testFleets.ts'
import { SIZE } from '../../src/games/seabattle/types.ts'
import type { Cell, Fleet, Ship } from '../../src/games/seabattle/types.ts'
import { check } from '../check.ts'
import type { Step } from '../check.ts'

type Game = typeof import('../../src/games/seabattle/game.ts')

/** The context for a check about a fleet and the shots at it. */
const seaContext = (fleet: Fleet, shots: readonly Cell[] = []) => [
  { label: 'grid (row 0 is the top row)', text: drawSea(fleet, shots) },
  { label: 'key', text: KEY },
]

const describeCell = ({ col, row }: Cell) => `{ col: ${col}, row: ${row} }`

/** One cell per line, sorted, because their order doesn't matter. */
const describeCells = (cells: readonly Cell[]) =>
  [...cells]
    .sort((a, b) => a.row - b.row || a.col - b.col)
    .map(describeCell)
    .join('\n') || 'an empty list'

/** A list of cells as it would be written in code. */
const writeCells = (cells: readonly Cell[]) =>
  `[${cells.map(describeCell).join(', ')}]`

const writeShip = ({ start, length, direction }: Ship) =>
  `{ start: ${describeCell(start)}, length: ${length}, direction: '${direction}' }`

const has = (cells: readonly Cell[], { col, row }: Cell) =>
  cells.some((each) => each.col === col && each.row === row)

const ALL: Cell[] = Array.from({ length: SIZE * SIZE }, (_, index) => ({
  col: index % SIZE,
  row: Math.floor(index / SIZE),
}))

/** The letter of a ship in its fleet, the way `drawSea` shows it. */
const describeShipIn = (fleet: Fleet) => (found: Ship | undefined) => {
  if (typeof found !== 'object') return String(found)
  const index = fleet.indexOf(found)
  return index === -1
    ? 'a ship that isn’t in the fleet'
    : `ship ${'abcdefghij'[index]}`
}

/** What is right and wrong about a fleet. */
function describeFleet(fleet: readonly Ship[]): string {
  const broken = fleet.findIndex((each) => typeof each?.start !== 'object')
  if (broken !== -1) return `ship ${broken + 1} is ${String(fleet[broken])}`
  const problems = fleetProblems(fleet)
  return [
    `${fleet.length} ships, lengths ${fleet.map((each) => each.length).join(' ')}`,
    problems.length === 0
      ? 'none off the grid or touching'
      : problems.join('\n'),
  ].join('\n')
}

const fine = '5 ships, lengths 5 4 3 3 2\nnone off the grid or touching'

/** Two ships a little apart. */
const pair: Fleet = [ship(2, 2, 3), ship(7, 5, 4, 'down')]

/** Three ships: across, down and a short one in the top row. */
const trio: Fleet = [
  ship(1, 1, 4, 'down'),
  ship(4, 6, 3),
  ship(8, 0, 2, 'down'),
]

/** Three ships to sink. */
const targets: Fleet = [ship(0, 0, 3), ship(5, 2, 2, 'down'), ship(2, 6, 4)]
const [a, b, c] = targets.map(cellsOf)

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'shipCells',
    file: 'step01-shipCells.ts',
    goal: 'List the squares a ship covers.',
    hint: 'Make an empty list, and a for loop that counts i from 0 up to, but not including, ship.length. For a ship across, push { col: ship.start.col + i, row: ship.start.row }. For a ship down, add i to the row instead.',
    tryIt:
      'Place your fleet: every ship is as long as it should be. Press Turn, or the R key, to place one down instead of across.',
    checks: ({ shipCells }) =>
      [
        ship(2, 3, 3),
        ship(7, 5, 4, 'down'),
        ship(0, 0, 2),
        ship(9, 8, 5, 'down'),
      ].map((each) =>
        check(
          `shipCells(${writeShip(each)})`,
          () => shipCells(each),
          describeCells(cellsOf(each)),
          describeCells,
        ),
      ),
  },
  {
    name: 'fitsOnGrid',
    file: 'step02-fitsOnGrid.ts',
    goal: 'Check that a ship stays on the grid.',
    hint: 'cells.every(…) is true when your test is true for every cell. A cell is on the grid when its col and its row are both at least 0 and less than SIZE.',
    tryIt:
      'Point at the right or bottom edge of your grid: a ship that would stick out turns red and dashed, and won’t go there.',
    checks: ({ fitsOnGrid }) => {
      const fits = (cells: Cell[], expected: boolean) =>
        check(
          `fitsOnGrid(${writeCells(cells)})`,
          () => fitsOnGrid(cells),
          String(expected),
        )
      return [
        fits(
          [
            { col: 0, row: 0 },
            { col: 1, row: 0 },
          ],
          true,
        ),
        fits(
          [
            { col: 9, row: 7 },
            { col: 9, row: 8 },
            { col: 9, row: 9 },
          ],
          true,
        ),
        fits(
          [
            { col: 8, row: 4 },
            { col: 9, row: 4 },
            { col: 10, row: 4 },
          ],
          false,
        ),
        fits(
          [
            { col: 3, row: 9 },
            { col: 3, row: 10 },
          ],
          false,
        ),
        fits(
          [
            { col: -1, row: 5 },
            { col: 0, row: 5 },
          ],
          false,
        ),
      ]
    },
  },
  {
    name: 'touchesFleet',
    file: 'step03-touchesFleet.ts',
    goal: 'Keep a new ship away from the others.',
    hint: 'Three loops, one inside the other: over the ships of the fleet, over the squares of each ship (from shipCells), and over cells. Return true as soon as the column difference and the row difference, each with Math.abs, are both 1 or less. After the loops, return false.',
    tryIt:
      'Try to place a ship on another one, or right next to it: it turns red and won’t go there. Ships need water between them, even at the corners.',
    checks: ({ touchesFleet }) => {
      const touches = (cells: Cell[], expected: boolean) =>
        check(
          `touchesFleet(${writeCells(cells)}, fleet)`,
          () => touchesFleet(cells, pair),
          String(expected),
          String,
          [
            {
              label: 'fleet (a, b) and cells (*)',
              text: drawSea(pair, [], cells),
            },
          ],
        )
      return [
        touches([{ col: 3, row: 2 }], true),
        touches(
          [
            { col: 0, row: 3 },
            { col: 1, row: 3 },
          ],
          true,
        ),
        touches(
          [
            { col: 6, row: 0 },
            { col: 6, row: 1 },
            { col: 6, row: 2 },
          ],
          false,
        ),
        touches(
          [
            { col: 8, row: 9 },
            { col: 9, row: 9 },
          ],
          true,
        ),
        check(
          'touchesFleet([{ col: 0, row: 0 }], [])',
          () => touchesFleet([{ col: 0, row: 0 }], []),
          'false',
        ),
      ]
    },
  },
  {
    name: 'randomFleet',
    file: 'step04-randomFleet.ts',
    goal: 'Put a whole fleet at random places.',
    hint: 'Math.floor(random() * options.length) is a random position in the list options, and options[position] is the ship at that position. Stuck? Follow the numbered plan in the file, one line of it at a time.',
    tryIt:
      'Press Random a few times: your fleet lands somewhere new every time. The computer hides its fleet at random too now.',
    checks: ({ randomFleet }) => {
      const twice = (first: number, second: number) => [
        randomFleet(randomFrom(first)),
        randomFleet(randomFrom(second)),
      ]
      const same = ([one, other]: Ship[][]) =>
        JSON.stringify(one) === JSON.stringify(other)
          ? 'the same fleet'
          : 'different fleets'
      return [
        check(
          'randomFleet(random)',
          () => randomFleet(randomFrom(1)),
          fine,
          describeFleet,
        ),
        check(
          'randomFleet(() => 0.9999)',
          () => randomFleet(() => 0.9999),
          fine,
          describeFleet,
        ),
        check(
          'randomFleet(random) twice, with the same random numbers',
          () => twice(2, 2),
          'the same fleet',
          same,
        ),
        check(
          'randomFleet(random) twice, with other random numbers',
          () => twice(3, 4),
          'different fleets',
          same,
        ),
        check(
          'randomFleet(random) for 10 different random numbers',
          () =>
            Array.from({ length: 10 }, (_, seed) =>
              randomFleet(randomFrom(seed + 10)),
            ).flat(),
          'ships across and ships down',
          (ships) => {
            const across = ships.some((each) => each?.direction === 'across')
            const down = ships.some((each) => each?.direction === 'down')
            if (across && down) return 'ships across and ships down'
            return across
              ? 'only ships across'
              : down
                ? 'only ships down'
                : 'no ships'
          },
        ),
      ]
    },
  },
  {
    name: 'hasCell',
    file: 'step05-hasCell.ts',
    goal: 'Find out whether a list has a certain square.',
    hint: 'cells.some(…) is true when your test is true for at least one cell in the list. The test: each.col === cell.col && each.row === cell.row.',
    tryIt:
      'Start a battle and click a square you fired at before: nothing happens. And the computer moves on from A1 now, along the top row.',
    checks: ({ hasCell }) => {
      const two = [
        { col: 2, row: 3 },
        { col: 4, row: 5 },
      ]
      const find = (cells: Cell[], cell: Cell, expected: boolean) =>
        check(
          `hasCell(${writeCells(cells)}, ${describeCell(cell)})`,
          () => hasCell(cells, cell),
          String(expected),
        )
      return [
        find(two, { col: 4, row: 5 }, true),
        find(two, { col: 2, row: 3 }, true),
        find(two, { col: 5, row: 4 }, false),
        find(two, { col: 2, row: 5 }, false),
        find([], { col: 0, row: 0 }, false),
      ]
    },
  },
  {
    name: 'shipAt',
    file: 'step06-shipAt.ts',
    goal: 'Find the ship on a square.',
    hint: 'fleet.find(…) gives the first ship for which your test is true, or undefined if there is none. The test: hasCell(shipCells(ship), cell).',
    tryIt:
      'Fire at the enemy waters until you hit something: a hit gets a red marker with a cross. The computer’s hits on your ships show too.',
    checks: ({ shipAt }) => {
      const at = (cell: Cell, expected: string) =>
        check(
          `shipAt(fleet, ${describeCell(cell)})`,
          () => shipAt(trio, cell),
          expected,
          describeShipIn(trio),
          seaContext(trio),
        )
      return [
        at({ col: 1, row: 3 }, 'ship a'),
        at({ col: 6, row: 6 }, 'ship b'),
        at({ col: 8, row: 0 }, 'ship c'),
        at({ col: 2, row: 3 }, 'undefined'),
        at({ col: 7, row: 6 }, 'undefined'),
      ]
    },
  },
  {
    name: 'isSunk',
    file: 'step07-isSunk.ts',
    goal: 'Find out whether a ship is sunk.',
    hint: 'shipCells(ship).every(…) is true when your test is true for every square of the ship. The test: hasCell(shots, cell).',
    tryIt:
      'Hit every square of an enemy ship: it sinks and shows on their grid, dark red. Its picture beside Enemy waters is crossed out.',
    checks: ({ isSunk }) => {
      const across = ship(3, 4, 3)
      const down = ship(6, 1, 2, 'down')
      const sunk = (each: Ship, shots: Cell[], expected: boolean) =>
        check(
          `isSunk(ship a, shots), with shots ${writeCells(shots)}`,
          () => isSunk(each, shots),
          String(expected),
          String,
          seaContext([each], shots),
        )
      return [
        sunk(
          across,
          [
            { col: 4, row: 4 },
            { col: 9, row: 9 },
            { col: 5, row: 4 },
            { col: 3, row: 4 },
          ],
          true,
        ),
        sunk(
          across,
          [
            { col: 3, row: 4 },
            { col: 4, row: 4 },
          ],
          false,
        ),
        sunk(across, [], false),
        sunk(
          down,
          [
            { col: 6, row: 2 },
            { col: 6, row: 1 },
          ],
          true,
        ),
        sunk(
          down,
          [
            { col: 6, row: 1 },
            { col: 7, row: 1 },
          ],
          false,
        ),
      ]
    },
  },
  {
    name: 'shipsLeft',
    file: 'step08-shipsLeft.ts',
    goal: 'Count the ships that are still afloat.',
    hint: 'fleet.filter(…) keeps the ships for which your test is true. Keep the ones that are not sunk: ! turns true into false and false into true. Then .length tells you how many are left.',
    tryIt:
      'Sink a ship: the Their ships counter at the top goes down. Your ships goes down when the computer sinks one of yours.',
    checks: ({ shipsLeft }) => {
      const left = (shots: Cell[], expected: number) =>
        check(
          'shipsLeft(fleet, shots)',
          () => shipsLeft(targets, shots),
          String(expected),
          String,
          seaContext(targets, shots),
        )
      return [
        left([], 3),
        left([...a, { col: 9, row: 9 }], 2),
        left([...c, b[0], ...a], 1),
        left([...b, ...c, ...a], 0),
        check('shipsLeft([], [])', () => shipsLeft([], []), '0'),
      ]
    },
  },
  {
    name: 'fleetSunk',
    file: 'step09-fleetSunk.ts',
    goal: 'Find out whether a whole fleet is sunk.',
    hint: 'fleet.every(…) is true when every ship passes your test: isSunk(ship, shots). Or use your shipsLeft from the step before.',
    tryIt:
      'Sink all five enemy ships to win! The game counts your wins and losses, for each level.',
    checks: ({ fleetSunk }) => {
      const sunk = (shots: Cell[], expected: boolean) =>
        check(
          'fleetSunk(fleet, shots)',
          () => fleetSunk(targets, shots),
          String(expected),
          String,
          seaContext(targets, shots),
        )
      return [
        sunk([...c, ...a, ...b], true),
        sunk([...c, ...a, b[1], { col: 9, row: 0 }], false),
        sunk([], false),
      ]
    },
  },
  {
    name: 'computerShot',
    file: 'step10-computerShot.ts',
    goal: 'Let the computer fire at a random free square.',
    hint: 'Push every free { col, row } onto a list, say free. Then free[Math.floor(random() * free.length)] is a random square from it, and undefined if the list is empty.',
    tryIt:
      'Play on Easy: the computer’s shots land all over your grid now. On Hard it fires at every other square, all over the grid too.',
    checks: ({ computerShot }) => {
      const randoms = [0, 0.2, 0.4, 0.6, 0.99]
      const differentSquares = (cells: (Cell | undefined)[]) => {
        const count = new Set(
          cells.map((cell) => (cell ? describeCell(cell) : 'undefined')),
        ).size
        return count === 1
          ? 'the same square every time'
          : `${count} different squares`
      }
      const topRows = ALL.filter((cell) => cell.row < 8)
      const twoLeft = ALL.filter(
        (cell) =>
          !has(
            [
              { col: 3, row: 4 },
              { col: 9, row: 9 },
            ],
            cell,
          ),
      )
      return [
        check(
          'computerShot([], random), with 5 different random numbers',
          () => randoms.map((number) => computerShot([], () => number)),
          '5 different squares',
          differentSquares,
        ),
        check(
          'computerShot(shots, random), with 5 different random numbers, where shots has every square of rows 0 to 7',
          () => randoms.map((number) => computerShot(topRows, () => number)),
          '5 different squares\nall in rows 8 and 9',
          (cells) =>
            `${differentSquares(cells)}\n${
              cells.every((cell) => cell && cell.row >= 8 && cell.row <= 9)
                ? 'all in rows 8 and 9'
                : 'not all in rows 8 and 9'
            }`,
        ),
        check(
          'computerShot(shots, () => 0) and computerShot(shots, () => 0.99), with 2 squares left',
          () => [
            computerShot(twoLeft, () => 0),
            computerShot(twoLeft, () => 0.99),
          ],
          describeCells([
            { col: 3, row: 4 },
            { col: 9, row: 9 },
          ]),
          (cells) =>
            cells.every((cell) => cell !== undefined)
              ? describeCells(cells as Cell[])
              : cells
                  .map((cell) => (cell ? describeCell(cell) : 'undefined'))
                  .join('\n'),
          [
            {
              label: 'shots (o)',
              text: drawGrid((cell) => (has(twoLeft, cell) ? 'o' : '.')),
            },
          ],
        ),
        check(
          'computerShot(shots, random), where shots has every square',
          () => computerShot(ALL, randomFrom(5)),
          'undefined',
          (cell) => (cell ? describeCell(cell) : 'undefined'),
        ),
      ]
    },
  },
  {
    name: 'cellsAround',
    file: 'step11-cellsAround.ts',
    goal: 'List the squares next to a square.',
    hint: 'Make the four cells, such as { col: col - 1, row } on the left, then keep the ones on the grid with filter. Your fitsOnGrid can tell you: fitsOnGrid([cell]).',
    tryIt:
      'Play on Hard: once the computer hits one of your ships, it fires around the hit and follows the ship until it sinks. Can you still beat it?',
    checks: ({ cellsAround }) =>
      [
        [
          { col: 4, row: 5 },
          [
            { col: 3, row: 5 },
            { col: 5, row: 5 },
            { col: 4, row: 4 },
            { col: 4, row: 6 },
          ],
        ],
        [
          { col: 0, row: 0 },
          [
            { col: 1, row: 0 },
            { col: 0, row: 1 },
          ],
        ],
        [
          { col: 9, row: 4 },
          [
            { col: 8, row: 4 },
            { col: 9, row: 3 },
            { col: 9, row: 5 },
          ],
        ],
        [
          { col: 6, row: 9 },
          [
            { col: 5, row: 9 },
            { col: 7, row: 9 },
            { col: 6, row: 8 },
          ],
        ],
      ].map(([cell, expected]) =>
        check(
          `cellsAround(${describeCell(cell as Cell)})`,
          () => cellsAround(cell as Cell),
          describeCells(expected as Cell[]),
          describeCells,
        ),
      ),
  },
]
