/**
 * Step 5: take the jumped peg off
 *
 * Return the board after the peg at `from` jumps to `to`.
 *
 * The first line makes a new board: `board.map((pegs) => [...pegs])` copies
 * every row, so changing `next` leaves `board` as it was. That matters,
 * because the game keeps every old board, for Undo. The next two lines move
 * the peg: the hole at `from` gets empty, and the one at `to` gets the peg.
 *
 * But the peg it jumps over stays where it is. Take it off: find its cell
 * with `middleOf(from, to)`, and make that hole empty in `next` too.
 */
import type { Board, Cell } from '../../src/games/pegsolitaire/types.ts'
import { middleOf } from './step03-middleOf.ts'

export function jump(board: Board, from: Cell, to: Cell): Board {
  const next = board.map((pegs) => [...pegs])
  next[from.row][from.col] = false
  next[to.row][to.col] = true
  // TODO: take the peg in between off the board.
  return next
}
