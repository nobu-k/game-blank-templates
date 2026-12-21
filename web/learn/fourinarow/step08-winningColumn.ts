/**
 * Step 8: look one disc ahead
 *
 * Return a column where `disc` would get four in a row right away, or -1 if
 * there is none:
 *
 *     0 1 2 3 4 5 6
 *     . . . . . . .
 *     . . . . . . .
 *     . . . . . . .       winningColumn(board, 'red') is 0
 *     . . R . . . .       winningColumn(board, 'yellow') is 1
 *     . . Y Y Y . .
 *     . R R R Y . .
 *
 * Yellow can't win in column 5: a disc there falls to the bottom row.
 *
 * Try each column with room: drop `disc` there and ask `winner` about the
 * new board. You wrote all the functions you need already.
 *
 * The computer on Medium asks this twice: first where it can win, and then
 * where you can win, so that it can block you there. Right now it never finds
 * a column, so Medium plays at random.
 */
import type { Board, Disc } from '../../src/games/fourinarow/types.ts'
import { dropDisc } from './step02-dropDisc.ts'
import { validColumns } from './step04-validColumns.ts'
import { winner } from './step06-winner.ts'

export function winningColumn(board: Board, disc: Disc): number {
  // TODO: replace this line.
  return -1
}
