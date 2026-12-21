/**
 * Step 5: spot three or four of a kind
 *
 * `counts` comes from your `countFaces`. Return true if at least `n` dice
 * show the same face, whichever face that is:
 *
 *     dice      [4, 4, 2, 4, 4]
 *     counts    [0, 0, 1, 0, 4, 0, 0]
 *
 *     hasOfAKind(counts, 3)    true: four 4s are three 4s and one more
 *     hasOfAKind(counts, 4)    true
 *     hasOfAKind(counts, 5)    false
 *
 * Right now this asks whether some face shows on exactly `n` dice, so four
 * 4s don't count as three of a kind.
 */
export function hasOfAKind(counts: readonly number[], n: number): boolean {
  // TODO: replace this line.
  return counts.includes(n)
}
