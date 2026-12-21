"""The logic of Four in a Row as small functions, in the order in which the
exercises in learn/fourinarow/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.fourinarow.model import COLS, DIRECTIONS, ROWS, Board, Cell, Direction, Disc, Win


def lowest_empty_row(board: Board, col: int) -> int | None:
    """The row where a disc dropped into col lands, or None if col is full."""
    for row in range(ROWS - 1, -1, -1):
        if board[row][col] is None:
            return row
    return None


def drop_disc(board: Board, col: int, disc: Disc) -> Board:
    """The board with disc dropped into col, or the same board if it's full."""
    row = lowest_empty_row(board, col)
    if row is None:
        return board
    new_board = [list(cells) for cells in board]
    new_board[row][col] = disc
    return new_board


def next_disc(board: Board) -> Disc:
    """Whose turn it is. Red begins, so it's red's turn whenever both have
    played equally often."""
    discs = [disc for cells in board for disc in cells]
    return "red" if discs.count("red") == discs.count("yellow") else "yellow"


def valid_columns(board: Board) -> list[int]:
    """The columns that still have room, from left to right."""
    return [col for col in range(COLS) if board[0][col] is None]


def line_of_four(board: Board, start: Cell, direction: Direction) -> list[Cell]:
    """The four cells from start on in direction, if they all hold the same
    disc, or an empty list if they don't."""
    cells = []
    for step in range(4):
        col = start.col + step * direction.col
        row = start.row + step * direction.row
        if not (0 <= col < COLS and 0 <= row < ROWS):
            return []
        cells.append(Cell(col, row))
    disc = board[start.row][start.col]
    if disc is None or any(board[cell.row][cell.col] != disc for cell in cells):
        return []
    return cells


def winner(board: Board) -> Win | None:
    """Who has four in a row, and where, or None if nobody has."""
    for row in range(ROWS):
        for col in range(COLS):
            disc = board[row][col]
            if disc is None:
                continue
            for direction in DIRECTIONS:
                cells = line_of_four(board, Cell(col, row), direction)
                if len(cells) == 4:
                    return Win(disc, cells)
    return None


def is_full(board: Board) -> bool:
    """Whether every space has a disc."""
    return len(valid_columns(board)) == 0


def winning_column(board: Board, disc: Disc) -> int | None:
    """A column where disc gets four in a row at once, or None if none does."""
    for col in valid_columns(board):
        won = winner(drop_disc(board, col, disc))
        if won is not None and won.disc == disc:
            return col
    return None


def minimax(board: Board, disc: Disc, depth: int) -> int:
    """How the game goes for disc if both players play their best for the next
    depth discs: 1 if disc surely wins by then, -1 if it surely loses, and 0
    if that's not decided yet, or it's a draw."""
    won = winner(board)
    if won is not None:
        return 1 if won.disc == disc else -1
    if depth == 0 or is_full(board):
        return 0
    turn = next_disc(board)
    results = [minimax(drop_disc(board, col, turn), disc, depth - 1) for col in valid_columns(board)]
    return max(results) if turn == disc else min(results)
