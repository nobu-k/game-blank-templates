/**
 * Step 2: switch one light
 *
 * Return a new board on which the light at `cell` is switched: on becomes
 * off, and off becomes on. Every other light stays as it was.
 *
 *     . # .                              . # .
 *     # # #   flip(board, { col: 0,      . # #
 *     . # .         row: 1 })    --->    . # .
 *
 * Make a new board, and leave `board` itself unchanged: Restart goes back
 * to the board the game started with.
 *
 * The cell can also be off the board, such as `{ col: -1, row: 0 }`. Then
 * nothing is switched: return a board with every light as it was.
 *
 * Right now this returns the board unchanged, so pressing a light does
 * nothing.
 *
 * `map` makes a new list from an old one: `[1, 2, 3].map((n) => n * 10)` is
 * `[10, 20, 30]`. The function you give it can take a second parameter, the
 * place in the list: `['a', 'b'].map((letter, i) => i)` is `[0, 1]`.
 */
import type { Board, Cell } from '../../src/games/lightsout/types.ts'

export function flip(board: Board, { col, row }: Cell): Board {
  // TODO: replace this line.
  return board
}
