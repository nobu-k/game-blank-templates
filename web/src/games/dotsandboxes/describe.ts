/** Words for dots, lines and counts, for the text on the page. */
import { endsOf } from './geometry.ts'
import type { Line, Player, Point } from './types.ts'

const COLUMNS = 'ABCDEFGH'

/** Dots are named like on a map: A1 is the top left one, B1 the one beside it. */
export function dotName({ x, y }: Point): string {
  return `${COLUMNS[x] ?? '?'}${y + 1}`
}

/** Such as "A1 to B1" for the top left line across. */
export function lineName(line: Line): string {
  const [from, to] = endsOf(line)
  return `${dotName(from)} to ${dotName(to)}`
}

/** Such as "1 box" or "3 boxes". */
export function boxCount(count: number): string {
  return `${count} ${count === 1 ? 'box' : 'boxes'}`
}

export function playerName(player: Player): string {
  return player === 'blue' ? 'Blue' : 'Red'
}
