/**
 * Step 10: clear around a number
 *
 * Say a square shows 2, and you have flagged two of its neighbors. Then its
 * other neighbors must be safe. Clicking the number reveals them all at once:
 *
 *     . . . .                     0 0 0 0
 *     . 1 . .        --->         0 1 1 1
 *     . . F .                     0 1 F .
 *     . . . .                     0 1 . .
 *
 *               chord(board, { col: 1, row: 1 })
 *
 * Return the board with every neighbor of `cell` revealed, the way
 * `revealArea` reveals them, but only if:
 *
 *   - the square at `cell` is revealed, and
 *   - the number of flags among its neighbors is the same as its number.
 *
 * Otherwise return `board` as it is. If a flag is wrong, a mine gets revealed,
 * and the game is lost. That's the risk!
 */
import type { Board, Cell } from '../../src/games/minesweeper/types.ts'
import { neighborsOf } from './step02-neighborsOf.ts'
import { countMinesAround } from './step04-countMinesAround.ts'
import { revealArea } from './step05-revealArea.ts'

export function chord(board: Board, cell: Cell): Board {
  // TODO: replace this line.
  return board
}
