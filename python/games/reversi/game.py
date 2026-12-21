"""The logic of Reversi as small functions, in the order in which the
exercises in learn/reversi/ build them up. Each is the solution to one exercise.
"""

from __future__ import annotations

from games.reversi.model import DIRECTIONS, SIZE, Board, Cell, Direction, DiscCounts, Player, Square


def piece_at(board: Board, cell: Cell) -> Square:
    """The disc at cell, or None if its square is empty or off the board."""
    col, row = cell
    if 0 <= row < len(board) and 0 <= col < len(board[row]):
        return board[row][col]
    return None


def next_cell(cell: Cell, direction: Direction) -> Cell:
    """The cell one step from cell in direction, on the board or not."""
    return Cell(cell.col + direction.col, cell.row + direction.row)


def place_discs(board: Board, cells: list[Cell], player: Player) -> Board:
    """The board with a disc of player on every one of cells."""
    new_board = [list(squares) for squares in board]
    for cell in cells:
        new_board[cell.row][cell.col] = player
    return new_board


def flips_in_direction(board: Board, cell: Cell, direction: Direction, player: Player) -> list[Cell]:
    """The discs that a disc of player on cell would flip in one direction: a
    line of the other player's discs that ends in one of player's own."""
    line = []
    current = cell
    for _ in range(SIZE - 1):
        current = next_cell(current, direction)
        piece = piece_at(board, current)
        if piece is None:
            return []
        if piece == player:
            return line
        line.append(current)
    return []


def flips_for(board: Board, cell: Cell, player: Player) -> list[Cell]:
    """Every disc that a disc of player on cell would flip."""
    flips = []
    for direction in DIRECTIONS:
        flips.extend(flips_in_direction(board, cell, direction, player))
    return flips


def legal_moves(board: Board, player: Player) -> list[Cell]:
    """The empty cells where player flips something, row by row."""
    moves = []
    for row in range(SIZE):
        for col in range(SIZE):
            cell = Cell(col, row)
            if piece_at(board, cell) is None and len(flips_for(board, cell, player)) > 0:
                moves.append(cell)
    return moves


def count_discs(board: Board) -> DiscCounts:
    """How many discs each player has on the board."""
    counts = {"yellow": 0, "purple": 0}
    for squares in board:
        for square in squares:
            if square is not None:
                counts[square] += 1
    return counts


def next_player(board: Board, player: Player) -> Player | None:
    """Whose turn it is after player has moved: the other player's if they can
    move, else player's again, or None when neither can: the game is over."""
    other = "purple" if player == "yellow" else "yellow"
    if len(legal_moves(board, other)) > 0:
        return other
    if len(legal_moves(board, player)) > 0:
        return player
    return None


def most_flips(board: Board, player: Player) -> Cell | None:
    """The first of the moves that flip the most discs, or None if there's none."""
    best = None
    best_count = 0
    for move in legal_moves(board, player):
        count = len(flips_for(board, move, player))
        if count > best_count:
            best = move
            best_count = count
    return best


def square_value(cell: Cell) -> int:
    """How good a square is to have: corners are the best, the squares next to
    them the worst, and the rest of the edge is better than the middle."""

    def is_edge(index: int) -> bool:
        return index == 0 or index == SIZE - 1

    def is_near_edge(index: int) -> bool:
        return index <= 1 or index >= SIZE - 2

    col, row = cell
    if is_edge(col) and is_edge(row):
        return 10
    if is_near_edge(col) and is_near_edge(row):
        return -2
    if is_edge(col) or is_edge(row):
        return 1
    return 0
