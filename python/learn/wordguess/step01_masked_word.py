"""
Step 1: show the letters you found

The board hides the word: you see a tile for each of its letters. This
function decides what the tiles show. `word` is the hidden word, in
capital letters, and `guessed` is the list of letters guessed so far.

Return the word with every letter that isn't in `guessed` changed to
BLANK, which is '_'. A blank shows as an empty tile.

    masked_word('BANANA', [])           --->   '______'
    masked_word('BANANA', ['A'])        --->   '_A_A_A'
    masked_word('BANANA', ['N', 'A'])   --->   '_ANANA'

Right now this returns only blanks, so the letters you guess never show.

One way to do it:

  1. Start with an empty string: shown = ''
  2. Go through the letters of the word one by one: for letter in word:
  3. For each letter, add it to `shown` if it is in `guessed`, and add
     BLANK if it isn't. `letter in guessed` tells you which, and
     shown += 'A' puts an A at the end of `shown`.
  4. After the loop, return `shown`.
"""

from games.wordguess.model import BLANK


def masked_word(word: str, guessed: list[str]) -> str:
    # TODO: replace this line.
    return BLANK * len(word)
