"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions. What the step functions return is checked on the way, so that a
learner's mistake shows as a clear message on the crash screen.
"""

from __future__ import annotations

import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.checkers.model import (
    DRAW_TURNS,
    PLAYERS,
    SIZE,
    Board,
    Cell,
    Direction,
    GameState,
    LastMove,
    Level,
    Move,
    Piece,
    PieceCounts,
    Player,
    Players,
)


def other_player(player: Player) -> Player:
    return "blue" if player == "yellow" else "yellow"


def is_on_board(cell: Cell | None) -> bool:
    return cell is not None and 0 <= cell.col < SIZE and 0 <= cell.row < SIZE


#: Every cell of the board, row by row from the top.
CELLS: tuple[Cell, ...] = tuple(Cell(col, row) for row in range(SIZE) for col in range(SIZE))


def short(value) -> str:
    """value as Python writes it, cut short if it's long."""
    text = repr(value)
    return text if len(text) <= 80 else text[:77] + "..."


def is_number(value) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


def as_cell(value) -> Cell | None:
    """value as a Cell, or None if it isn't a pair of whole numbers."""
    if isinstance(value, tuple) and len(value) == 2 and all(is_number(each) for each in value):
        return Cell(*value)
    return None


def as_piece(value) -> Piece | None:
    """value as a Piece, or None if it isn't one: a player and whether it's a king."""
    if isinstance(value, tuple) and len(value) == 2 and value[0] in PLAYERS and isinstance(value[1], bool):
        return Piece(*value)
    return None


def as_board(value, name: str) -> Board:
    """What the step function name returned, as a board of SIZE rows of SIZE squares."""
    if not (
        isinstance(value, (list, tuple))
        and len(value) == SIZE
        and all(isinstance(squares, (list, tuple)) and len(squares) == SIZE for squares in value)
    ):
        raise TypeError(f"{name} returned {short(value)} instead of a board of {SIZE} rows of {SIZE} squares")
    board = []
    for squares in value:
        row = []
        for square in squares:
            piece = as_piece(square)
            if square is not None and piece is None:
                raise TypeError(f"{name} returned a board with {short(square)} on a square, which isn't a Piece or None")
            row.append(piece)
        board.append(row)
    return board


def to_move(value) -> Move | None:
    """value as a Move, or None if it isn't one: two cells and a cell or None."""
    if isinstance(value, tuple) and len(value) == 3:
        from_, to, captured = (as_cell(part) for part in value)
        if from_ is not None and to is not None and (captured is not None or value[2] is None):
            return Move(from_, to, captured)
    return None


def as_move(value, name: str) -> Move | None:
    """What the step function name returned, as a move, or None."""
    if value is None:
        return None
    move = to_move(value)
    if move is None:
        raise TypeError(f"{name} returned {short(value)}, which isn't a Move or None")
    return move


def as_moves(value, name: str) -> list[Move]:
    """What the step function name returned, as a list of moves on the board."""
    if not isinstance(value, (list, tuple)):
        raise TypeError(f"{name} returned {short(value)} instead of a list of moves")
    moves = []
    for item in value:
        move = to_move(item)
        if move is None:
            raise TypeError(f"{name} returned a list with {short(item)} in it, which isn't a Move")
        if is_on_board(move.from_) and is_on_board(move.to) and (move.captured is None or is_on_board(move.captured)):
            moves.append(move)
    return moves


def as_directions(value, name: str) -> list[Direction]:
    """What the step function name returned, as a list of directions."""
    if not isinstance(value, (list, tuple)):
        raise TypeError(f"{name} returned {short(value)} instead of a list of directions")
    directions = []
    for item in value:
        cell = as_cell(item)
        if cell is None:
            raise TypeError(f"{name} returned a list with {short(item)} in it, which isn't a Direction")
        directions.append(Direction(*cell))
    return directions


def as_player(value, name: str) -> Player | None:
    if value is None or value in PLAYERS:
        return value
    raise TypeError(f"{name} returned {short(value)} instead of 'yellow', 'blue' or None")


def as_counts(value, name: str) -> PieceCounts:
    if isinstance(value, dict) and all(is_number(value.get(player)) for player in PLAYERS):
        return {player: value[player] for player in PLAYERS}
    raise TypeError(f"{name} returned {short(value)} instead of a dict such as {{'yellow': 12, 'blue': 12}}")


def copy_board(board: Board) -> Board:
    return [list(squares) for squares in board]


def square_at(board: Board, cell: Cell) -> Piece | None:
    """The piece on a square, read straight from the board so that it shows
    even before piece_at works."""
    return board[cell.row][cell.col] if is_on_board(cell) else None


def piece_on(rules: ModuleType, board: Board, cell: Cell | None) -> Piece | None:
    """What piece_at says stands on cell, if it's a piece."""
    return as_piece(rules.piece_at(copy_board(board), cell)) if cell is not None else None


def has_pieces(board: Board, player: Player) -> bool:
    return any(square_at(board, cell) is not None and square_at(board, cell).player == player for cell in CELLS)


def start_game(rules: ModuleType, players: Players, level: Level) -> GameState:
    board = as_board(rules.start_board(), "start_board")
    return GameState(players, level, board, "yellow", None, None, None, 0)


def is_computers_turn(state: GameState) -> bool:
    return state.players == 1 and state.turn == "blue"


def is_draw(state: GameState) -> bool:
    """Whether the game has ended in a draw."""
    return state.quiet_turns >= DRAW_TURNS


def winner_of(rules: ModuleType, state: GameState) -> Player | None:
    """The winner, or None while the game goes on or ended in a draw."""
    if state.chain is not None or is_draw(state):
        return None
    return as_player(rules.winner(copy_board(state.board), state.turn), "winner")


def is_over(rules: ModuleType, state: GameState) -> bool:
    return is_draw(state) or winner_of(rules, state) is not None


def jumps_of(rules: ModuleType, board: Board, cell: Cell) -> list[Move]:
    return as_moves(rules.jumps_from(copy_board(board), cell), "jumps_from")


def current_moves(rules: ModuleType, state: GameState) -> list[Move]:
    """The moves the player whose turn it is may make now: only more jumps
    with the same piece in the middle of a jump, else every legal move."""
    if is_over(rules, state):
        return []
    if state.chain is not None:
        return jumps_of(rules, state.board, state.chain)
    return as_moves(rules.legal_moves(copy_board(state.board), state.turn), "legal_moves")


def find_move(moves: list[Move], from_: Cell, to: Cell) -> Move | None:
    return next((move for move in moves if move.from_ == from_ and move.to == to), None)


def after_move(rules: ModuleType, board: Board, move: Move) -> Board:
    """The board after move, as apply_move makes it."""
    return as_board(rules.apply_move(copy_board(board), move), "apply_move")


def play(rules: ModuleType, state: GameState, move: Move) -> GameState:
    """Makes move for the player whose turn it is. After a jump, the same piece
    goes on jumping while it can, unless it has just been crowned. Otherwise
    the turn goes to the other player."""
    board, turn = state.board, state.turn
    piece = piece_on(rules, board, move.from_)
    after = after_move(rules, board, move)
    now = piece_on(rules, after, move.to)
    crowned = piece is not None and not piece.is_king and now is not None and now.is_king
    captured = move.captured
    goes_on = captured is not None and not crowned and len(jumps_of(rules, after, move.to)) > 0
    is_quiet = captured is None and piece is not None and piece.is_king
    count = (state.last_move.count if state.last_move is not None else 0) + 1
    return replace(
        state,
        board=after,
        turn=turn if goes_on else other_player(turn),
        chain=move.to if goes_on else None,
        picked=move.to if goes_on else None,
        last_move=LastMove(turn, move, piece_on(rules, board, captured), crowned, count),
        quiet_turns=state.quiet_turns + 1 if is_quiet else 0,
    )


def pick(rules: ModuleType, state: GameState, cell: Cell) -> GameState:
    """A click or Enter on cell: picks up the piece there, or moves the picked
    piece there. Anywhere else puts the picked piece down."""
    if is_computers_turn(state) or is_over(rules, state):
        return state
    if state.picked is not None:
        move = find_move(current_moves(rules, state), state.picked, cell)
        if move is not None:
            return play(rules, state, move)
    if state.chain is not None:
        return state
    piece = piece_on(rules, state.board, cell)
    if piece is not None and piece.player == state.turn:
        return state if state.picked == cell else replace(state, picked=cell)
    return state if state.picked is None else replace(state, picked=None)


def drop(rules: ModuleType, state: GameState, from_: Cell, to: Cell) -> GameState:
    """A piece dragged from one square and dropped on another."""
    if is_computers_turn(state) or is_over(rules, state):
        return state
    if state.chain is not None and state.chain != from_:
        return state
    move = find_move(current_moves(rules, state), from_, to)
    if move is not None:
        return play(rules, state, move)
    piece = piece_on(rules, state.board, from_)
    return replace(state, picked=from_) if piece is not None and piece.player == state.turn else state


def let_go(state: GameState) -> GameState:
    """Puts the picked piece down, unless it's in the middle of a jump."""
    return state if state.picked is None or state.chain is not None else replace(state, picked=None)


def computer(rules: ModuleType, state: GameState, move: Move) -> GameState:
    """The computer makes move, if it's a move it may make now."""
    if not is_computers_turn(state):
        return state
    found = find_move(current_moves(rules, state), move.from_, move.to)
    return play(rules, state, found) if found is not None else state


def new_game(rules: ModuleType, state: GameState) -> GameState:
    return start_game(rules, state.players, state.level)


def choose_players(rules: ModuleType, state: GameState, players: Players) -> GameState:
    return start_game(rules, players, state.level)


def choose_level(rules: ModuleType, state: GameState, level: Level) -> GameState:
    return start_game(rules, state.players, level)


def computer_move(rules: ModuleType, state: GameState, random: Callable[[], float] = randomness.random) -> Move | None:
    """The computer's next move, or None if it finds none.

    - Easy: any legal move.
    - Medium: the move choose_move picks, which looks one move ahead.

    In the middle of a jump, both go on jumping, preferring a jump after which
    the piece can jump again.
    """

    def pick_one(moves: list[Move]) -> Move | None:
        return moves[int(random() * len(moves))] if moves else None

    board, turn, chain, level = state.board, state.turn, state.chain, state.level
    if chain is not None:
        jumps = jumps_of(rules, board, chain)
        go_on = [jump for jump in jumps if jumps_of(rules, after_move(rules, board, jump), jump.to)]
        return pick_one(go_on if level == "medium" and go_on else jumps)
    if level == "easy":
        return pick_one(as_moves(rules.legal_moves(copy_board(board), turn), "legal_moves"))
    return as_move(rules.choose_move(copy_board(board), turn, random), "choose_move")
