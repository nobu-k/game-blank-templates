"""
Step 2: take a peg back

When you press Backspace, or the button next to the colors, the game calls
this function. Return a new list without the last peg of `guess`:

    remove_peg([0, 2, 3])   --->   [0, 2]
    remove_peg([5])         --->   []

Right now this returns `guess` as it is, so there's no taking pegs back.

Don't change `guess` with `pop`: make a new list. `items[start:end]` is a
new list with the items of `items` from `start` up to, but not including,
`end`. What should it give for an empty guess?
"""

from games.codebreaker.model import Code


def remove_peg(guess: Code) -> Code:
    # TODO: replace this line.
    return guess
