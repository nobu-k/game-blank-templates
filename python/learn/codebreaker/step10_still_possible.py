"""
Step 10: keep the codes that fit every answer

Return the codes that could still be the hidden one: those that would have
given the same answers as the real code to every guess so far. The Possible
number at the top counts them.

`history` has a Turn for every guess so far: the guess, and the answer it
got.

    Turn(guess=[0, 0, 1, 1], answer=Answer(right_place=1, wrong_place=0))

For each code in `codes`, pretend it's the hidden one: your
`answer(code, turn.guess)` is what the game would have said. Keep the code
if that has the same `right_place` and the same `wrong_place` as
`turn.answer`, for every turn.

Right now this keeps every code, so the Possible number never goes down.

`[code for code in codes if test]` gives a new list of the codes for which
a test is True. `all(test for turn in history)` is True when a test is True
for every turn.
"""

from games.codebreaker.model import Code, Turn
from learn.codebreaker.step07_answer import answer


def still_possible(codes: list[Code], history: list[Turn]) -> list[Code]:
    # TODO: replace this line.
    return codes
