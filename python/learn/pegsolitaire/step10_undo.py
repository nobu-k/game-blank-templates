"""
Step 10: undo

history is the list of every board of this game, oldest first: the board you
started with, the board after the first jump, and so on. The last one is the
board on the screen.

Return the history without its last board, so the one before it comes back.
But never take away the first board: when the history has only one, return
it as it is.

Don't change history itself: make a new list. Every jump made a new board and
left the old one alone, so going back is only a matter of dropping the newest
one.
"""

from games.pegsolitaire.model import Board


def undo(history: list[Board]) -> list[Board]:
    # TODO: replace this line.
    return history
