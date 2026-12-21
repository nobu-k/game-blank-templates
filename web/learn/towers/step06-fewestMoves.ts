/**
 * Step 6: how few moves can it take?
 *
 * A tower of 1 disc takes 1 move. A tower of 2 takes 3: the small disc to
 * the middle peg, the large one to the right peg, and the small one on top
 * of it. It goes on like this:
 *
 *     discs   1   2   3   4    5
 *     moves   1   3   7   15   31
 *
 * Each number is twice the one before, plus 1. Add 1 to each of them, and
 * you get 2, 4, 8, 16 and 32: 2 multiplied by itself, as many times as there
 * are discs.
 *
 * Return the fewest moves for a tower of `size` discs. The page shows it
 * as Fewest at the top. Right now it says one move per disc, which is too
 * few for any tower of more than one disc. Try it!
 */
export function fewestMoves(size: number): number {
  // TODO: replace this line.
  return size
}
