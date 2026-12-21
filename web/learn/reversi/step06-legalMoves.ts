/**
 * Step 6: find the moves
 *
 * You may only put a disc on an empty square where it flips at least one of
 * the other player's discs. Return all those cells for `player`, row by row
 * from the top left.
 *
 * At the start, yellow has four moves, marked *:
 *
 *     . . . * . . . .      row 2
 *     . . * P Y . . .      row 3
 *     . . . Y P * . .      row 4
 *     . . . . * . . .      row 5
 *
 * The dots on the board show this list, and the computer picks its moves
 * from it. Right now it holds every empty square, so you can play anywhere,
 * even where nothing flips.
 */
import { SIZE } from '../../src/games/reversi/types.ts'
import type { Board, Cell, Player } from '../../src/games/reversi/types.ts'
import { pieceAt } from './step01-pieceAt.ts'
import { flipsFor } from './step05-flipsFor.ts'

export function legalMoves(board: Board, player: Player): Cell[] {
  // TODO: keep only the cells where a disc of `player` flips something.
  const moves: Cell[] = []
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      if (pieceAt(board, { col, row }) === null) moves.push({ col, row })
    }
  }
  return moves
}
