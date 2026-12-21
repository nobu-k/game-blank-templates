/**
 * Step 10: know the good squares
 *
 * Some squares are worth more than others. A disc in a corner can never be
 * flipped back. A disc next to a corner often lets the other player take
 * that corner. And a disc on the edge can only be trapped along the edge.
 * Here is what each square is worth:
 *
 *              col 0  1  2  3  4  5  6  7
 *     row 0       10 -2  1  1  1  1 -2 10
 *     row 1       -2 -2  0  0  0  0 -2 -2
 *     row 2        1  0  0  0  0  0  0  1
 *     row 3        1  0  0  0  0  0  0  1
 *     row 4        1  0  0  0  0  0  0  1
 *     row 5        1  0  0  0  0  0  0  1
 *     row 6       -2 -2  0  0  0  0 -2 -2
 *     row 7       10 -2  1  1  1  1 -2 10
 *
 * Return the value of the square at `cell`:
 *
 *   - 10 for a corner: its column is 0 or 7, and so is its row.
 *   - -2 next to a corner: its column is 0, 1, 6 or 7, and so is its row.
 *   - 1 for the rest of the edge.
 *   - 0 for every other square.
 *
 * The order matters: test for a corner first.
 *
 * The computer on Hard adds up the values of its squares and takes away
 * those of yours. It plays the move that gives it the best total, even after
 * your best answer. Right now every square is worth 0, so Hard only tries to
 * leave you few moves.
 */
import type { Cell } from '../../src/games/reversi/types.ts'

export function squareValue({ col, row }: Cell): number {
  // TODO: replace this line.
  return 0
}
