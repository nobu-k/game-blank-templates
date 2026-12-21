"""Works out a puzzle from its clues alone, one line at a time, the way people
do: a square that is filled in every way a line's clue fits is filled for
sure, and one that is empty in every way is empty for sure. The game uses it
to pick Random puzzles that have one answer and need no guessing. It's not
one of the steps, so it doesn't use them.
"""

from __future__ import annotations

from games.nonogram.model import Clues, Grid

#: What is known about a square: filled (True), empty (False) or not yet (None).
Known = bool | None


def fits(clue, length: int) -> bool:
    """Whether a clue is a list of whole numbers above 0 that fits in length."""
    if not isinstance(clue, (list, tuple)):
        return False
    if not all(isinstance(run, int) and not isinstance(run, bool) and run > 0 for run in clue):
        return False
    return sum(clue) + len(clue) - 1 <= length


def settle(given, known: list[Known]) -> list[Known] | None:
    """What is known about a line once its clue is taken into account, or None
    if the clue can't be placed on it at all."""
    length = len(known)
    if not fits(given, length):
        return None
    clue = list(given)
    can_fill = [False] * length
    can_empty = [False] * length
    line = [False] * length
    ways = 0
    # The room the runs from index on need, with a gap before each.
    room = [sum(run + 1 for run in clue[index:]) for index in range(len(clue) + 1)]

    def place(index: int, start: int) -> None:
        nonlocal ways
        if index == len(clue):
            if any(known[at] is True for at in range(start, length)):
                return
            ways += 1
            for at, is_filled in enumerate(line):
                if is_filled:
                    can_fill[at] = True
                else:
                    can_empty[at] = True
            return
        run = clue[index]
        at = start
        while at + run + room[index + 1] <= length:
            # Squares skipped over stay empty, so none of them may be filled.
            if at > start and known[at - 1] is True:
                break
            blocked = any(square is False for square in known[at : at + run])
            if not blocked and not (at + run < length and known[at + run] is True):
                line[at : at + run] = [True] * run
                place(index + 1, at + run + 1)
                line[at : at + run] = [False] * run
            at += 1

    place(0, 0)
    if ways == 0:
        return None
    return [each if each is not None else None if can_fill[at] == can_empty[at] else can_fill[at] for at, each in enumerate(known)]


def clue_at(clues, index: int):
    """The clue of a line, or [] if there is none."""
    if not isinstance(clues, (list, tuple)) or index >= len(clues) or clues[index] is None:
        return []
    return clues[index]


def solve_by_lines(clues: Clues, size: int) -> Grid | None:
    """The only grid that fits the clues, if line logic alone can find it.
    None if it can't, because the puzzle needs guessing, has several answers
    or none."""
    known: list[list[Known]] = [[None] * size for _ in range(size)]
    is_changing = True
    while is_changing:
        is_changing = False
        for index in range(size):
            row = settle(clue_at(clues.rows, index), known[index])
            column = settle(clue_at(clues.columns, index), [squares[index] for squares in known])
            if row is None or column is None:
                return None
            for other in range(size):
                if known[index][other] != row[other]:
                    known[index][other] = row[other]
                    is_changing = True
                if known[other][index] is None and column[other] is not None:
                    known[other][index] = column[other]
                    is_changing = True
    if any(square is None for squares in known for square in squares):
        return None
    return [["filled" if is_filled else "empty" for is_filled in squares] for squares in known]
