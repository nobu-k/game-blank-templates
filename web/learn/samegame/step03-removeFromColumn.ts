/**
 * Step 3: take tiles out of a column
 *
 * `column` is a list of tiles from bottom to top. `tiles` are the ones that have
 * to go. Some of them may be in other columns: ignore those.
 *
 * Return a new list with the tiles that stay, in the same order. Leave
 * `column` itself unchanged.
 *
 * You don't have to write any code to make tiles fall. Can you see why?
 * A tile's row is its place in the list, so when a tile below it is gone, its
 * row number goes down by itself.
 */
import type { Column, Tile } from '../../src/games/samegame/types.ts'

export function removeFromColumn(
  column: Column,
  tiles: readonly Tile[],
): Column {
  // TODO: replace this line.
  return column
}
