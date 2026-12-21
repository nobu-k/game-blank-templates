"""
Step 9: rate the game

Once the tower is across, the panel over the board rates the game, from
the moves it took and the fewest it could have taken, which your
fewest_moves from step 6 knows:

    moves                                    rating
    the fewest                               "Perfect!"
    up to one and a half times the fewest    "Very good"
    up to twice the fewest                   "Good"
    more                                     "Solved"

With 3 discs, the fewest is 7. So 7 moves is "Perfect!", 10 moves is
"Very good" and 14 moves is "Good".

Return the rating. Right now every game gets "Solved".
"""

from learn.towers.step06_fewest_moves import fewest_moves


def rating(moves: int, size: int) -> str:
    # TODO: replace this line.
    return "Solved"
