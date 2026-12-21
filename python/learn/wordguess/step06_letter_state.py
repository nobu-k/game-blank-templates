"""
Step 6: color the keys

The keys under the board can show which letters you tried: green for a
letter in the word, crossed out for a wrong one. A key you used can't be
pressed again. This function tells each key how to look.

Return one of three words:

  - 'unused' if `letter` isn't in `guessed`
  - 'wrong'  if it is in `guessed`, but not in `word`
  - 'right'  if it is in `guessed`, and in `word` too

    letter_state('CAT', ['A', 'B'], 'A')   --->   'right'
    letter_state('CAT', ['A', 'B'], 'B')   --->   'wrong'
    letter_state('CAT', ['A', 'B'], 'T')   --->   'unused'    not tried yet

Right now every key is 'unused', so they all look the same.

Your is_miss from step 3 helps here too. A function can have more than
one return: it stops at the first one it gets to.
"""

from games.wordguess.model import LetterState
from learn.wordguess.step03_is_miss import is_miss


def letter_state(word: str, guessed: list[str], letter: str) -> LetterState:
    # TODO: replace this line.
    return "unused"
