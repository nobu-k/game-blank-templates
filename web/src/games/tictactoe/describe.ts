/** Words for squares and lines, for the text on the page. */
import type { Line } from './types.ts'

const SQUARE_NAMES = [
  'top left',
  'top middle',
  'top right',
  'middle left',
  'center',
  'middle right',
  'bottom left',
  'bottom middle',
  'bottom right',
]

/** Such as "top left" for square 0. */
export function squareName(square: number): string {
  return SQUARE_NAMES[square] ?? `square ${square + 1}`
}

/** Such as "across the top row" for [0, 1, 2]. */
export function lineName([a, b]: Line): string {
  if (b - a === 1) return `across the ${['top', 'middle', 'bottom'][a / 3]} row`
  if (b - a === 3) return `down the ${['left', 'middle', 'right'][a]} column`
  return `diagonally from the top ${a === 0 ? 'left' : 'right'}`
}
