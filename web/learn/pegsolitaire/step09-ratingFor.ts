/**
 * Step 9: rate the game
 *
 * When the game ends, the panel over the board rates it, from the number of
 * pegs left and whether there's a peg in the center hole:
 *
 *     pegs left               rating
 *     1, in the center        'Perfect!'
 *     1, anywhere else        'Excellent'
 *     2                       'Very good'
 *     3 or 4                  'Good'
 *     5 or more               'Keep trying'
 *
 * Return the rating. Right now every game gets 'Game over'.
 *
 * Careful: with two pegs left, one of them may be in the center. That's
 * still 'Very good'.
 */
export function ratingFor(pegs: number, pegInCenter: boolean): string {
  // TODO: replace this line.
  return 'Game over'
}
