/** Words for squares and ships, for the text on the page. */
import { FLEET, SHIP_NAMES } from './types.ts'
import type { Cell, Fleet, Ship } from './types.ts'

export const COLUMN_NAMES = 'ABCDEFGHIJ'

/** Such as "C4" for { col: 2, row: 3 }: the column's letter, then the row. */
export function cellName({ col, row }: Cell): string {
  return `${COLUMN_NAMES[col] ?? '?'}${row + 1}`
}

/** The name of the ship at this place in a fleet, such as "carrier". */
export function shipName(index: number): string {
  return SHIP_NAMES[index] ?? 'ship'
}

/** The name of a ship in its fleet. */
export function nameOf(fleet: Fleet, ship: Ship): string {
  return shipName(fleet.indexOf(ship))
}

/** Such as "carrier (5 squares)". */
export function shipWithLength(index: number): string {
  return `${shipName(index)} (${FLEET[index]} squares)`
}
