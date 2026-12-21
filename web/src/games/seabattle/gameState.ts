/** Puts the functions in game.ts together into a game that can be played. */
import {
  cellsAround,
  computerShot,
  fitsOnGrid,
  fleetSunk,
  hasCell,
  isSunk,
  randomFleet,
  shipAt,
  shipCells,
  touchesFleet,
} from './game.ts'
import { randomFrom } from './random.ts'
import { FLEET, SIZE } from './types.ts'
import type {
  Cell,
  Fleet,
  GameState,
  Level,
  Score,
  Ship,
  ShotResult,
  Tally,
} from './types.ts'

export type GameAction =
  | { type: 'place'; cell: Cell }
  | { type: 'turn' }
  | { type: 'undo' }
  | { type: 'random'; seed: number }
  | { type: 'start' }
  | { type: 'fire'; cell: Cell }
  | { type: 'computer'; cell: Cell }
  | { type: 'new'; seed: number }
  | { type: 'level'; level: Level }

/** Every square of the grid, row by row. */
export const ALL_CELLS: readonly Cell[] = Array.from(
  { length: SIZE * SIZE },
  (_, index) => ({ col: index % SIZE, row: Math.floor(index / SIZE) }),
)

export function isOnGrid({ col, row }: Cell): boolean {
  return (
    Number.isInteger(col) &&
    Number.isInteger(row) &&
    col >= 0 &&
    col < SIZE &&
    row >= 0 &&
    row < SIZE
  )
}

export function startGame(level: Level, tally: Tally, seed: number): GameState {
  return {
    level,
    tally,
    phase: 'placing',
    direction: 'across',
    playerFleet: [],
    computerFleet: randomFleet(randomFrom(seed)),
    playerShots: [],
    computerShots: [],
  }
}

/** The next ship to place, starting at `cell`, or undefined if none is left. */
export function nextShip(state: GameState, cell: Cell): Ship | undefined {
  const length = FLEET[state.playerFleet.length]
  if (state.phase !== 'placing' || length === undefined) return undefined
  return { start: cell, length, direction: state.direction }
}

/** Why a ship can't go where it is, or null if it can. */
export function placementProblem(
  ship: Ship,
  fleet: Fleet,
): 'off the grid' | 'touching' | null {
  const cells = shipCells(ship)
  if (!fitsOnGrid(cells)) return 'off the grid'
  if (touchesFleet(cells, fleet)) return 'touching'
  return null
}

export function isFleetComplete(fleet: Fleet): boolean {
  return fleet.length >= FLEET.length
}

/** What a shot at `cell` found, once `shots` (which include it) were fired. */
export function shotResult(
  fleet: Fleet,
  shots: readonly Cell[],
  cell: Cell,
): ShotResult {
  const ship = shipAt(fleet, cell)
  if (ship === undefined) return 'miss'
  return isSunk(ship, shots) ? 'sunk' : 'hit'
}

/** Who sank the other's whole fleet, if anyone has yet. */
export function winnerOf(state: GameState): 'player' | 'computer' | null {
  if (state.phase !== 'battle') return null
  if (fleetSunk(state.computerFleet, state.playerShots)) return 'player'
  if (fleetSunk(state.playerFleet, state.computerShots)) return 'computer'
  return null
}

/** You fire first, then the two of you take turns. */
export function whoseTurn(state: GameState): 'player' | 'computer' | null {
  if (state.phase !== 'battle' || winnerOf(state) !== null) return null
  return state.playerShots.length <= state.computerShots.length
    ? 'player'
    : 'computer'
}

/** The tally with this game's result added, once it has a winner. */
function addResult(state: GameState): GameState {
  const winner = winnerOf(state)
  if (winner === null) return state
  const score: Score = state.tally[state.level]
  const next =
    winner === 'player'
      ? { ...score, wins: score.wins + 1 }
      : { ...score, losses: score.losses + 1 }
  return { ...state, tally: { ...state.tally, [state.level]: next } }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const isPlacing = state.phase === 'placing'

  switch (action.type) {
    case 'place': {
      const ship = nextShip(state, action.cell)
      if (!ship || placementProblem(ship, state.playerFleet) !== null) {
        return state
      }
      return { ...state, playerFleet: [...state.playerFleet, ship] }
    }

    case 'turn':
      if (!isPlacing) return state
      return {
        ...state,
        direction: state.direction === 'across' ? 'down' : 'across',
      }

    case 'undo':
      if (!isPlacing || state.playerFleet.length === 0) return state
      return { ...state, playerFleet: state.playerFleet.slice(0, -1) }

    case 'random':
      if (!isPlacing) return state
      return { ...state, playerFleet: randomFleet(randomFrom(action.seed)) }

    case 'start':
      if (!isPlacing || !isFleetComplete(state.playerFleet)) return state
      return { ...state, phase: 'battle' }

    case 'fire': {
      const { cell } = action
      if (whoseTurn(state) !== 'player' || !isOnGrid(cell)) return state
      if (hasCell(state.playerShots, cell)) return state
      return addResult({ ...state, playerShots: [...state.playerShots, cell] })
    }

    case 'computer': {
      const { cell } = action
      if (whoseTurn(state) !== 'computer' || !isOnGrid(cell)) return state
      return addResult({
        ...state,
        computerShots: [...state.computerShots, cell],
      })
    }

    case 'new':
      return startGame(state.level, state.tally, action.seed)

    case 'level':
      if (whoseTurn(state) !== null) return state
      return { ...state, level: action.level }
  }
}

/** The square on the other side of `middle` from `cell`. */
function beyond(cell: Cell, middle: Cell): Cell {
  return { col: 2 * middle.col - cell.col, row: 2 * middle.row - cell.row }
}

/**
 * Where the computer fires next at `fleet`, your fleet, after `shots`. It only
 * uses what you'd tell it across the table: miss, hit or sunk.
 *
 * - Easy: any square it hasn't fired at.
 * - Hard: next to a hit on a ship that isn't sunk yet, in line with two hits
 *   if it has them. Otherwise only every other square, like the black squares
 *   of a chessboard: even the shortest ship covers one of those.
 *
 * Undefined if it finds no square.
 */
export function computerTarget(
  fleet: Fleet,
  shots: readonly Cell[],
  level: Level,
  random: () => number = Math.random,
): Cell | undefined {
  if (level === 'easy') return computerShot(shots, random)

  const pick = <T>(options: readonly T[]) =>
    options[Math.floor(random() * options.length)]
  const sunk = fleet.filter((ship) => isSunk(ship, shots))
  const openHits = shots.filter((cell) => {
    const ship = shipAt(fleet, cell)
    return ship !== undefined && !isSunk(ship, shots)
  })
  // Ships never touch, so nothing can be next to a sunk ship.
  const isOpen = (cell: Cell) =>
    isOnGrid(cell) && !hasCell(shots, cell) && !touchesFleet([cell], sunk)

  const targets = openHits.flatMap((hit) =>
    cellsAround(hit)
      .filter(isOpen)
      .map((cell) => ({ cell, hit })),
  )
  // Two hits side by side are on the same ship, and ships are straight.
  const inLine = targets.filter(({ cell, hit }) =>
    hasCell(openHits, beyond(cell, hit)),
  )
  if (inLine.length > 0) return pick(inLine).cell
  if (targets.length > 0) return pick(targets).cell

  const ruledOut = ALL_CELLS.filter((cell) => !isOpen(cell))
  const oddSquares = ALL_CELLS.filter(({ col, row }) => (col + row) % 2 === 1)
  return (
    computerShot([...ruledOut, ...oddSquares], random) ??
    computerShot(ruledOut, random) ??
    computerShot(shots, random)
  )
}
