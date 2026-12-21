/**
 * Step 3: put discs on the board
 *
 * Return a new board with a disc of `player` on every cell in `cells`.
 * Whatever was on those squares before is replaced: that's how discs will
 * flip later on.
 *
 *     row 3 of board:          . . . P Y . . .
 *     placeDiscs(board, [{ col: 2, row: 3 }], 'yellow')
 *     row 3 of the result:     . . Y P Y . . .
 *
 * Leave `board` itself unchanged, so that the computer can try out moves
 * without making them. That takes some care with a list of lists:
 * `[...board]` makes a new list, but its rows are the same rows as in
 * `board`. Put a disc in one of them and `board` changes too. So copy
 * every row as well.
 *
 * When you click a square, the game calls this with that one cell. Right
 * now it returns `board` as it is, so clicking does nothing.
 */
import type { Board, Cell, Player } from '../../src/games/reversi/types.ts'

export function placeDiscs(
  board: Board,
  cells: readonly Cell[],
  player: Player,
): Board {
  // TODO: replace this line.
  return board
}
