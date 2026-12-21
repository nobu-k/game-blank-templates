"""
Step 8: notice when the code is cracked

`answer` is what the game said about a guess, such as
`Answer(right_place=2, wrong_place=1)`. Return True when it means that the
guess is the code: all CODE_LENGTH pegs, which is 4, have the right color
in the right place.

Right now this always returns False, so even four dots don't end the game.
"""

from games.codebreaker.model import CODE_LENGTH, Answer


def is_solved(answer: Answer) -> bool:
    # TODO: replace this line.
    return False
