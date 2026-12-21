"""The logic of Mancala as small functions, in the order in which the
exercises in learn/mancala/ build them up. Each is the solution to one exercise.

The board is a list of 14 numbers: the stones in each pit and store.

        12  11  10   9   8   7      purple's pits
    13                           6
         0   1   2   3   4   5      green's pits
"""

from __future__ import annotations

import random
from typing import Callable

from games.mancala.model import PLAYERS, Board, Player, Sowing


def pits_of(player: Player) -> list[int]:
    """The numbers of player's six pits: 0 to 5 for green, 7 to 12 for purple."""
    first = 0 if player == "green" else 7
    pits = []
    for pit in range(first, first + 6):
        pits.append(pit)
    return pits


def store_of(player: Player) -> int:
    """The number of player's store: 6 for green, 13 for purple."""
    return 6 if player == "green" else 13


def next_pit(pit: int, player: Player) -> int:
    """Where player's next stone goes after pit: one further on, 0 after 13,
    but never into the other player's store."""
    other = "purple" if player == "green" else "green"
    after = (pit + 1) % 14
    if after == store_of(other):
        after = (after + 1) % 14
    return after


def sow(board: Board, pit: int, player: Player) -> Sowing:
    """player picks up the stones in pit and drops them one at a time into the
    pits after it. The new board, and where the last stone landed."""
    new_board = list(board)
    stones = new_board[pit]
    new_board[pit] = 0
    last = pit
    for _ in range(stones):
        last = next_pit(last, player)
        new_board[last] += 1
    return Sowing(new_board, last)


def is_extra_turn(last: int, player: Player) -> bool:
    """Whether player goes again: their last stone landed in their own store."""
    return last == store_of(player)


def opposite_pit(pit: int) -> int:
    """The pit across the board from pit: 0 and 12, 1 and 11, ... 5 and 7."""
    return 12 - pit


def capture(board: Board, last: int, player: Player) -> Board:
    """The board after player's last stone landed in last. If that is one of
    their own pits and it was empty, so it holds only that stone now, the
    stone and the stones across from it go into their store."""
    if last not in pits_of(player) or board[last] != 1:
        return board
    across = opposite_pit(last)
    new_board = list(board)
    new_board[store_of(player)] += new_board[last] + new_board[across]
    new_board[last] = 0
    new_board[across] = 0
    return new_board


def is_over(board: Board) -> bool:
    """Whether the game is over: all the pits on one side are empty."""
    return any(all(board[pit] == 0 for pit in pits_of(player)) for player in PLAYERS)


def sweep(board: Board) -> Board:
    """The board after each player puts the stones left in their pits into their store."""
    new_board = list(board)
    for player in PLAYERS:
        for pit in pits_of(player):
            new_board[store_of(player)] += new_board[pit]
            new_board[pit] = 0
    return new_board


def winner(board: Board) -> Player | None:
    """The player with more stones in their store, or None for a draw."""
    green = board[store_of("green")]
    purple = board[store_of("purple")]
    if green == purple:
        return None
    return "green" if green > purple else "purple"


def choose_move(board: Board, player: Player, random: Callable[[], float] = random.random) -> int | None:
    """The computer's pit on Medium, picked at random from the pits whose last
    stone lands in its store. If there are none, from the pits that capture,
    and if there are none of those either, from all pits with stones. None
    when player has no stones left to sow."""
    pits = [pit for pit in pits_of(player) if board[pit] > 0]
    store = store_of(player)
    again = [pit for pit in pits if is_extra_turn(sow(board, pit, player).last, player)]
    captures = []
    for pit in pits:
        sown, last = sow(board, pit, player)
        if capture(sown, last, player)[store] > sown[store]:
            captures.append(pit)
    choices = again or captures or pits
    if not choices:
        return None
    return choices[int(random() * len(choices))]
