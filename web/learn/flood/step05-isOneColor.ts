/**
 * Step 5: notice the win
 *
 * You win when the whole board has one color. Return `true` when every
 * square has the same color as the top-left one, and `false` as soon as one
 * doesn't.
 *
 * Right now this always says `false`: you can flood the whole board and
 * nothing happens.
 */
import { CORNER } from '../../src/games/flood/types.ts'
import type { Board } from '../../src/games/flood/types.ts'
import { colorAt } from './step01-colorAt.ts'
import { region } from './step04-region.ts'

export function isOneColor(board: Board): boolean {
  // TODO: replace this line.
  return false
}
