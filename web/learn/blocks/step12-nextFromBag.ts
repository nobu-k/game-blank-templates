/**
 * Step 12: shuffle the shapes
 *
 * Which shape comes next? Picking any shape at random can bring the same one
 * three times in a row, or keep the long I away for ages. So the game uses a
 * bag: all seven shapes go in, they come out one at a time in random order,
 * and once the bag is empty, all seven go back in. That way every shape comes
 * once in every seven pieces.
 *
 * `bag` lists the shapes still in the bag. Return the shape to play next and
 * the bag without it, as an object such as `{ shape: 'T', bag: ['S', 'Z'] }`.
 *
 * Right now this always takes the first shape, so the pieces come in the same
 * order every time: I, O, T, S, Z, J, L, and again. Take a random one
 * instead. `Math.floor(random() * shapes.length)` is a random position in
 * the list. Make the new bag without the shape at that position, and leave
 * `bag` itself as it is.
 */
import { SHAPES } from '../../src/games/blocks/types.ts'
import type { Draw, Shape } from '../../src/games/blocks/types.ts'

export function nextFromBag(
  bag: readonly Shape[],
  random: () => number = Math.random,
): Draw {
  // An empty bag gets all seven shapes again.
  const shapes = bag.length > 0 ? bag : SHAPES
  // TODO: take a random shape instead of the first.
  return { shape: shapes[0], bag: shapes.slice(1) }
}
