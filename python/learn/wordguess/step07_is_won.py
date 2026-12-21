"""
Step 7: win the game

Right now the game doesn't notice when you have found the word: it goes
on until the balloons are gone. This function tells it when you've won.

Return True if every letter of `word` is in `guessed`, and False if one
or more are missing. Wrong letters in `guessed` don't matter.

    is_won('CAT', ['T', 'X', 'A', 'C'])   --->   True
    is_won('CAT', ['C', 'A'])             --->   False    T is missing
    is_won('BANANA', ['N', 'A', 'B'])     --->   True

Your masked_word from step 1 can help: what does it give once every
letter is found? Or go through the letters of `word`, and return False
as soon as one isn't in `guessed`.
"""

from games.wordguess.model import BLANK
from learn.wordguess.step01_masked_word import masked_word


def is_won(word: str, guessed: list[str]) -> bool:
    # TODO: replace this line.
    return False
