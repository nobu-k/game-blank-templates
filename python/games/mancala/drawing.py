"""Boards drawn as text, for the checks in learn/mancala and the tests.
Nothing here uses the functions in game.py, so a check can never be wrong
because a step is."""

from __future__ import annotations

from games.mancala.model import Board


def board_from(drawing: str) -> Board:
    """Builds a board from a drawing that looks like it:

           2   0   5   3   1   4
       6                          10
           1   0   1   4   2   0

    The top row is purple's pits, 12 to 7 from left to right. The middle row
    is purple's store, 13, on the left, and green's, 6, on the right. The
    bottom row is green's pits, 0 to 5. Brackets around a number are ignored."""
    rows = [row.replace("[", " ").replace("]", " ").split() for row in drawing.split("\n")]
    top, stores, bottom = [[int(number) for number in row] for row in rows if row]
    board = [0] * 14
    for index, stones in enumerate(top):
        board[12 - index] = stones
    for index, stones in enumerate(bottom):
        board[index] = stones
    board[13], board[6] = stores
    return board


def _cell(value, is_marked: bool) -> str:
    """One pit or store, four characters wide: '  4 ', or '[ 4]' if it's marked."""
    text = str(value).rjust(2)
    return f"[{text}]" if is_marked else f" {text} "


def draw_board(board, marked=None) -> str:
    """Draws a board the way board_from reads it. marked puts brackets around
    one pit or store."""
    if not isinstance(board, (list, tuple)):
        return repr(board)

    def at(index: int) -> str:
        value = board[index] if index < len(board) else "-"
        return _cell(value, index == marked)

    def row(pits) -> str:
        return "    " + "".join(at(pit) for pit in pits)

    rows = [row([12, 11, 10, 9, 8, 7]), at(13) + " " * 24 + at(6), row([0, 1, 2, 3, 4, 5])]
    rows = [text.rstrip() for text in rows]
    if len(board) != 14:
        rows.append(f"({len(board)} numbers instead of 14)")
    return "\n".join(rows)


#: The number of each pit and store, where its stones would be.
PIT_NUMBERS = draw_board(list(range(14)))


def _pits_for(player: str) -> list[int]:
    return [0, 1, 2, 3, 4, 5] if player == "green" else [7, 8, 9, 10, 11, 12]


def _store_for(player: str) -> int:
    return 6 if player == "green" else 13


def play_out(board: Board, pit: int, player: str) -> tuple[Board, int]:
    """Sows by the rules, without the functions in game.py."""
    new_board = list(board)
    skip = _store_for("purple" if player == "green" else "green")
    stones = new_board[pit]
    last = pit
    new_board[pit] = 0
    while stones > 0:
        last = (last + 1) % 14
        if last == skip:
            continue
        new_board[last] += 1
        stones -= 1
    return new_board, last


def move_kind(board: Board, pit: int, player: str) -> str:
    """What sowing pit does for player: 'again' if their last stone lands in
    their store, 'capture' if it captures, or 'plain'."""
    sown, last = play_out(board, pit, player)
    if last == _store_for(player):
        return "again"
    if last in _pits_for(player) and sown[last] == 1:
        return "capture"
    return "plain"


def pits_with_stones(board: Board, player: str) -> list[int]:
    """The pits of player that hold stones."""
    return [pit for pit in _pits_for(player) if board[pit] > 0]
