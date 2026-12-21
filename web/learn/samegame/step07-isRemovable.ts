/**
 * Step 7: protect single tiles
 *
 * In SameGame you can only remove a group of two or more tiles. Right now a
 * single tile is enough, which makes the game far too easy.
 *
 * Return `true` if the group may be removed and `false` if not.
 */
import type { Tile } from '../../src/games/samegame/types.ts'

export function isRemovable(group: readonly Tile[]): boolean {
  // TODO: change this line.
  return group.length >= 1
}
