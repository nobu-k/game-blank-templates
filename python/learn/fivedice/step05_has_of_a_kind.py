"""
Step 5: spot three or four of a kind

`counts` comes from your `count_faces`. Return True if at least `n` dice
show the same face, whichever face that is:

    dice      [4, 4, 2, 4, 4]
    counts    [0, 0, 1, 0, 4, 0, 0]

    has_of_a_kind(counts, 3)    True: four 4s are three 4s and one more
    has_of_a_kind(counts, 4)    True
    has_of_a_kind(counts, 5)    False

Right now this asks whether some face shows on exactly `n` dice, so four
4s don't count as three of a kind.
"""


def has_of_a_kind(counts: list[int], n: int) -> bool:
    # TODO: replace this line.
    return n in counts
