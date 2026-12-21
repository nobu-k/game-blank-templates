/**
 * Step 6: notice when it's solved
 *
 * The puzzle is solved when the tiles are in order: 1 at index 0, 2 at
 * index 1, and so on, with the gap last. Return `true` if they are.
 *
 * Right now this always says `false`, so you could put every tile in its
 * place and nothing would happen. New game doesn't shuffle yet (that's the
 * next step), so the puzzle starts out solved: move a tile out of place and
 * back again to try it.
 */
import type { Tiles } from '../../src/games/fifteen/types.ts'

export function isSolved(tiles: Tiles): boolean {
  // TODO: replace this line.
  return false
}
