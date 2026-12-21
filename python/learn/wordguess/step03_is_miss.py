"""
Step 3: spot a wrong letter

After each guess, the line under the board says whether the letter is in
the word, and wrong letters are listed beside the balloons. This function
tells the game which letters are wrong.

Return True if `letter` is not in `word`, and False if it is:

    is_miss('CAT', 'B')   --->   True     there's no B in CAT
    is_miss('CAT', 'A')   --->   False

Right now this always returns False, so the game says yes to every letter.

`in` works on strings too: 'A' in 'CAT' is True. And `not in` is the
opposite: 'B' not in 'CAT' is True.
"""


def is_miss(word: str, letter: str) -> bool:
    # TODO: replace this line.
    return False
