"""
Step 3: know when a guess is ready

A guess can be checked once it has all its pegs: CODE_LENGTH, which is 4.
Return True when `guess` has that many, and False when it has fewer.

Right now this always returns False, so the Check button stays pale and
Enter does nothing.
"""

from games.codebreaker.model import CODE_LENGTH, Code


def is_complete(guess: Code) -> bool:
    # TODO: replace this line.
    return False
