"""
Step 2: guess by typing

When you press a key, the game calls this function with the key. A key
that types a character comes as that character: 'a' for the A key, or 'A'
while Shift is held down, '7' for the 7 key and ' ' for the space bar.
Other keys come by their name, as pygame.key.name() gives it: 'return' for
Enter, 'left shift', 'tab' and so on.

Return the capital letter for a letter key, and None for any other key:

    letter_for_key('a')        --->   'A'
    letter_for_key('Q')        --->   'Q'
    letter_for_key('return')   --->   None
    letter_for_key('7')        --->   None

Right now this returns None for every key, so typing does nothing.

key.upper() gives the key in capitals. ALPHABET is the string
'ABCDEFGHIJKLMNOPQRSTUVWXYZ', and `text in ALPHABET` tells you whether
`text` is in it. Careful: 'ABC' is in it too, and so is ''! A letter key
is one character long: len(key) == 1.
"""

from games.wordguess.model import ALPHABET


def letter_for_key(key: str) -> str | None:
    # TODO: replace this line.
    return None
