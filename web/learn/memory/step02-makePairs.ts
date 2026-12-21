/**
 * Step 2: make pairs
 *
 * Before a game, the game asks this function for the pictures to put on the
 * cards, one number for each card. Right now every card gets picture 0, so
 * all of them show the same red circle.
 *
 * Return a list in which each picture from 0 up to, but not including,
 * `pairCount` appears twice, side by side:
 *
 *     makePairs(3)   --->   [0, 0, 1, 1, 2, 2]
 *
 * The loop below already makes a list with the right number of cards. Change
 * what goes in it.
 */
export function makePairs(pairCount: number): number[] {
  // TODO: put each picture in the list twice, instead of 0 for every card.
  const pictures: number[] = []
  for (let card = 0; card < pairCount * 2; card++) {
    pictures.push(0)
  }
  return pictures
}
