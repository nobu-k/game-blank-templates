/**
 * The logic of Sea Battle as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { DIRECTIONS, FLEET, SIZE } from './types.ts'
import type { Cell, Fleet, Ship } from './types.ts'

/** The squares a ship covers, from its start onwards. */
export function shipCells(ship: Ship): Cell[] {
  const { start, length, direction } = ship
  const cells: Cell[] = []
  for (let i = 0; i < length; i++) {
    cells.push(
      direction === 'across'
        ? { col: start.col + i, row: start.row }
        : { col: start.col, row: start.row + i },
    )
  }
  return cells
}

/** Whether every one of the cells is on the grid. */
export function fitsOnGrid(cells: readonly Cell[]): boolean {
  return cells.every(
    ({ col, row }) => col >= 0 && col < SIZE && row >= 0 && row < SIZE,
  )
}

/** Whether any of the cells is on a ship of the fleet, or right next to one. */
export function touchesFleet(cells: readonly Cell[], fleet: Fleet): boolean {
  for (const ship of fleet) {
    for (const taken of shipCells(ship)) {
      for (const cell of cells) {
        const colGap = Math.abs(cell.col - taken.col)
        const rowGap = Math.abs(cell.row - taken.row)
        if (colGap <= 1 && rowGap <= 1) return true
      }
    }
  }
  return false
}

/**
 * A ship of every length in FLEET, in that order, each at a random place
 * where it fits on the grid and doesn't touch the ships before it.
 */
export function randomFleet(random: () => number = Math.random): Ship[] {
  const fleet: Ship[] = []
  for (const length of FLEET) {
    const options: Ship[] = []
    for (let row = 0; row < SIZE; row++) {
      for (let col = 0; col < SIZE; col++) {
        for (const direction of DIRECTIONS) {
          const ship = { start: { col, row }, length, direction }
          const cells = shipCells(ship)
          if (fitsOnGrid(cells) && !touchesFleet(cells, fleet)) {
            options.push(ship)
          }
        }
      }
    }
    fleet.push(options[Math.floor(random() * options.length)])
  }
  return fleet
}

/** Whether the list has a cell with the same column and row as `cell`. */
export function hasCell(cells: readonly Cell[], cell: Cell): boolean {
  return cells.some((each) => each.col === cell.col && each.row === cell.row)
}

/** The ship of the fleet that covers `cell`, or undefined if none does. */
export function shipAt(fleet: Fleet, cell: Cell): Ship | undefined {
  return fleet.find((ship) => hasCell(shipCells(ship), cell))
}

/** Whether every square of the ship has been fired at. */
export function isSunk(ship: Ship, shots: readonly Cell[]): boolean {
  return shipCells(ship).every((cell) => hasCell(shots, cell))
}

/** How many ships of the fleet are still afloat. */
export function shipsLeft(fleet: Fleet, shots: readonly Cell[]): number {
  return fleet.filter((ship) => !isSunk(ship, shots)).length
}

/** Whether every ship of the fleet is sunk. */
export function fleetSunk(fleet: Fleet, shots: readonly Cell[]): boolean {
  return fleet.every((ship) => isSunk(ship, shots))
}

/**
 * A random square that hasn't been fired at yet, or undefined if there is
 * none left.
 */
export function computerShot(
  shots: readonly Cell[],
  random: () => number = Math.random,
): Cell | undefined {
  const free: Cell[] = []
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      if (!hasCell(shots, { col, row })) free.push({ col, row })
    }
  }
  return free[Math.floor(random() * free.length)]
}

/** The squares left, right, above and below `cell` that are on the grid. */
export function cellsAround({ col, row }: Cell): Cell[] {
  const around = [
    { col: col - 1, row },
    { col: col + 1, row },
    { col, row: row - 1 },
    { col, row: row + 1 },
  ]
  return around.filter((cell) => fitsOnGrid([cell]))
}
