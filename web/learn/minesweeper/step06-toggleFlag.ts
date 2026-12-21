/**
 * Step 6: plant flags
 *
 * Flags mark the squares where you think a mine is. Return a new board in
 * which the square at `cell` has a flag if it had none, and none if it had
 * one. Only covered squares can have a flag: if the square is revealed,
 * leave it as it is.
 *
 * As in step 1, don't change `board` or its squares.
 *
 * Right now right-clicking does nothing.
 */
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'

export function toggleFlag(board: Board, cell: Cell): Board {
  // TODO: replace this line.
  return board
}
