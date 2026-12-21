"""The logic of Checkers as small functions, in the order in which the
exercises in learn/checkers build them up. Each is the solution to one exercise."""

from __future__ import annotations

import random
from typing import Callable

from games.checkers.model import SIZE, Board, Cell, Direction, Move, Piece, PieceCounts, Player, Square


def is_dark_square(cell: Cell) -> bool:
    """Whether cell is one of the dark squares, where the pieces stand. The
    corner at the top left is light. Cells off the board are never dark."""
    is_on_board = 0 <= cell.col < SIZE and 0 <= cell.row < SIZE
    return is_on_board and (cell.col + cell.row) % 2 == 1


def start_board() -> Board:
    """The board a game starts with: blue pieces on the dark squares of the top
    three rows, yellow ones on those of the bottom three, and no kings."""
    board = []
    for row in range(SIZE):
        squares = []
        for col in range(SIZE):
            square = None
            if is_dark_square(Cell(col, row)) and row < 3:
                square = Piece(player="blue", is_king=False)
            elif is_dark_square(Cell(col, row)) and row >= SIZE - 3:
                square = Piece(player="yellow", is_king=False)
            squares.append(square)
        board.append(squares)
    return board


def piece_at(board: Board, cell: Cell) -> Square:
    """The piece at cell, or None if its square is empty or off the board."""
    if 0 <= cell.row < len(board) and 0 <= cell.col < len(board[cell.row]):
        return board[cell.row][cell.col]
    return None


def forward_directions(piece: Piece) -> list[Direction]:
    """The diagonal directions a piece may move in: forward for a plain piece,
    which is up for yellow and down for blue, and all four ways for a king."""
    up = [Direction(col=-1, row=-1), Direction(col=1, row=-1)]
    down = [Direction(col=-1, row=1), Direction(col=1, row=1)]
    if piece.is_king:
        return up + down
    return up if piece.player == "yellow" else down


def simple_moves(board: Board, cell: Cell) -> list[Move]:
    """The moves of the piece at cell without a jump: one step onto an empty square."""
    piece = piece_at(board, cell)
    if piece is None:
        return []
    moves = []
    for direction in forward_directions(piece):
        to = Cell(col=cell.col + direction.col, row=cell.row + direction.row)
        if is_dark_square(to) and piece_at(board, to) is None:
            moves.append(Move(from_=cell, to=to, captured=None))
    return moves


def jumps_from(board: Board, cell: Cell) -> list[Move]:
    """The jumps for the piece at cell: over a piece of the other player right
    next to it, onto the empty square just beyond."""
    piece = piece_at(board, cell)
    if piece is None:
        return []
    jumps = []
    for direction in forward_directions(piece):
        over = Cell(col=cell.col + direction.col, row=cell.row + direction.row)
        to = Cell(col=cell.col + 2 * direction.col, row=cell.row + 2 * direction.row)
        jumped = piece_at(board, over)
        if jumped is not None and jumped.player != piece.player and is_dark_square(to) and piece_at(board, to) is None:
            jumps.append(Move(from_=cell, to=to, captured=over))
    return jumps


def apply_move(board: Board, move: Move) -> Board:
    """The board after move: the piece moves, the piece it jumps over comes
    off, and a piece that reaches the far row becomes a king."""
    from_, to, captured = move
    after = [list(squares) for squares in board]
    piece = after[from_.row][from_.col]
    after[from_.row][from_.col] = None
    if captured is not None:
        after[captured.row][captured.col] = None
    if piece is not None:
        far_row = 0 if piece.player == "yellow" else SIZE - 1
        if to.row == far_row:
            piece = Piece(player=piece.player, is_king=True)
    after[to.row][to.col] = piece
    return after


def legal_moves(board: Board, player: Player) -> list[Move]:
    """Every move player may make, row by row from the top left. Jumping is a
    must: if any piece can jump, only the jumps are allowed."""
    moves = []
    jumps = []
    for row in range(SIZE):
        for col in range(SIZE):
            cell = Cell(col, row)
            piece = piece_at(board, cell)
            if piece is not None and piece.player == player:
                moves.extend(simple_moves(board, cell))
                jumps.extend(jumps_from(board, cell))
    return jumps if jumps else moves


def winner(board: Board, player: Player) -> Player | None:
    """Who has won when it's player's turn: the other player if player can't
    move, which includes having no pieces left, or else nobody yet."""
    if legal_moves(board, player):
        return None
    return "blue" if player == "yellow" else "yellow"


def count_pieces(board: Board) -> PieceCounts:
    """How many pieces each player has on the board, kings included."""
    counts = {"yellow": 0, "blue": 0}
    for squares in board:
        for square in squares:
            if square is not None:
                counts[square.player] += 1
    return counts


def choose_move(board: Board, player: Player, random: Callable[[], float] = random.random) -> Move | None:
    """The move the computer plays on Medium, or None if player can't move. It
    looks one move ahead: after each of its moves, it expects the other player
    to answer with the move that leaves player the fewest pieces compared with
    theirs. Of the moves where that is best for player, it picks one at random."""
    other = "blue" if player == "yellow" else "yellow"
    best = []
    best_score = float("-inf")
    for move in legal_moves(board, player):
        after = apply_move(board, move)
        score = float("inf")
        for reply in legal_moves(after, other):
            counts = count_pieces(apply_move(after, reply))
            score = min(score, counts[player] - counts[other])
        if score > best_score:
            best = []
        if score >= best_score:
            best.append(move)
            best_score = score
    if not best:
        return None
    return best[int(random() * len(best))]
