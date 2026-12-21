"""Puts the functions in game.py together into a game that can be played.

Every function here that needs a rule takes `rules`: the module with the step
functions. A step that isn't finished yet can return anything, so what comes
back is checked before the game uses it.
"""

from __future__ import annotations

import math
import random as randomness
from dataclasses import replace
from types import ModuleType
from typing import Callable

from games.mancala.model import PITS, START_STONES, Board, Frame, GameState, Level, Match, Move, Player, Players

#: Every stone in the game: no move can sow more.
ALL_STONES = 2 * PITS * START_STONES


def other_player(player: Player) -> Player:
    return "purple" if player == "green" else "green"


def is_spot(index) -> bool:
    """Whether index is a pit or store on the board."""
    return isinstance(index, int) and not isinstance(index, bool) and 0 <= index < 14


def stones_in(board, index) -> int:
    """The stones in a pit or store. A step that isn't finished yet can put
    something other than a whole number there: that counts as none."""
    if not is_spot(index) or not isinstance(board, (list, tuple)) or index >= len(board):
        return 0
    stones = board[index]
    return stones if isinstance(stones, int) and not isinstance(stones, bool) and stones > 0 else 0


def as_board(name: str, value) -> Board:
    """What a step returned, if it is a board. A step that forgot to return
    gets a clear message, instead of a crash somewhere else later."""
    if isinstance(value, (list, tuple)) and len(value) == 14:
        return list(value)
    raise TypeError(f"{name} returned {value!r} instead of a board of 14 numbers")


def sowing(rules: ModuleType, board: Board, pit: int, player: Player) -> tuple[Board, object]:
    """rules.sow, with its result checked like as_board does."""
    result = rules.sow(list(board), pit, player)
    if isinstance(result, (tuple, list)) and len(result) == 2:
        sown, last = result
        return as_board("sow", sown), last
    raise TypeError(f"sow returned {result!r} instead of Sowing(board, last)")


def start_board() -> Board:
    """Four stones in every pit, and none in the stores."""
    return [0 if index in (6, 13) else START_STONES for index in range(14)]


def new_game() -> GameState:
    """A new game, which green begins."""
    return GameState(start_board(), "green")


def start_match(players: Players, level: Level) -> Match:
    return Match(players, level, new_game(), None, (), 0)


def own_pits(rules: ModuleType, player: Player) -> list[int]:
    """The pits of player, as far as pits_of knows them so far."""
    pits = rules.pits_of(player)
    return [pit for pit in pits if is_spot(pit)] if isinstance(pits, (list, tuple)) else []


def playable_pits(rules: ModuleType, board: Board, player: Player) -> list[int]:
    """The pits that player can sow: their own pits that hold stones."""
    return [pit for pit in own_pits(rules, player) if stones_in(board, pit) > 0]


def is_over(rules: ModuleType, board: Board) -> bool:
    return bool(rules.is_over(list(board)))


def can_sow(rules: ModuleType, game: GameState, pit) -> bool:
    """Whether the player whose turn it is can sow pit now."""
    return is_spot(pit) and not is_over(rules, game.board) and pit in playable_pits(rules, game.board, game.turn)


def store_owner(rules: ModuleType, index: int) -> Player | None:
    """The player whose store index is, as store_of says, if any."""
    return next((player for player in ("green", "purple") if rules.store_of(player) == index), None)


def _with_stones(board: Board, pit: int, stones: int) -> Board:
    """A copy of board with stones in pit."""
    copy = list(board)
    copy[pit] = stones
    return copy


def _emptied(before: Board, after: Board) -> list[int]:
    """The pits and stores that hold fewer stones in after than in before."""
    return [index for index in range(14) if stones_in(after, index) < stones_in(before, index)]


def _stones_moved(before: Board, after: Board, pits: list[int]) -> int:
    """How many stones the pits in pits lost from before to after."""
    return sum(stones_in(before, pit) - stones_in(after, pit) for pit in pits)


def frames_of(rules: ModuleType, board: Board, pit: int, player: Player, sown: Board, captured: Board, final: Board) -> list[Frame]:
    """The pictures of a move: the stones picked up, then the board after each
    stone, by sowing one stone, then two, and so on. That shows the sowing
    just as sow does it. Then a capture and a sweep, if there are any."""
    stones = stones_in(board, pit)
    if stones > ALL_STONES:
        return []
    frames = [Frame("pick", _with_stones(board, pit, 0), pit, stones, ())]
    for dropped in range(1, stones + 1):
        step_board, last = sowing(rules, _with_stones(board, pit, dropped), pit, player)
        frames.append(Frame("drop", step_board, last, stones - dropped, ()))
    hand = frames[-1].hand
    captured_pits = _emptied(sown, captured)
    if captured_pits:
        frames.append(Frame("capture", captured, hand, 0, tuple(captured_pits)))
    swept_pits = _emptied(captured, final)
    if swept_pits:
        frames.append(Frame("sweep", final, hand, 0, tuple(swept_pits)))
    return frames


def play_move(rules: ModuleType, game: GameState, pit: int) -> tuple[GameState, Move, list[Frame]]:
    """The player whose turn it is sows pit: the game after it, what
    happened, and the pictures that show it happening."""
    board, player = game.board, game.turn
    sown, last = sowing(rules, board, pit, player)
    captured = as_board("capture", rules.capture(list(sown), last, player))
    again = bool(rules.is_extra_turn(last, player))
    over = is_over(rules, captured)
    final = as_board("sweep", rules.sweep(list(captured))) if over else captured
    move = Move(
        player=player,
        pit=pit,
        stones=stones_in(board, pit),
        last=last,
        again=again and not over,
        captured=_stones_moved(sown, captured, _emptied(sown, captured)),
        swept=_stones_moved(captured, final, _emptied(captured, final)),
    )
    turn = player if again or over else other_player(player)
    return GameState(final, turn), move, frames_of(rules, board, pit, player, sown, captured, final)


def is_showing(match: Match) -> bool:
    """Whether the pictures of the latest move are still being shown."""
    return match.frame < len(match.frames)


def sow_pit(rules: ModuleType, match: Match, pit, animate: bool = True) -> Match:
    """The player whose turn it is sows pit, if they can. A move waits until
    the one before it has been shown."""
    if is_showing(match) or not can_sow(rules, match.game, pit):
        return match
    game, move, frames = play_move(rules, match.game, pit)
    return replace(match, game=game, last_move=move, frames=tuple(frames) if animate else (), frame=0)


def tick(match: Match) -> Match:
    """On to the next picture of the move."""
    return replace(match, frame=match.frame + 1) if is_showing(match) else match


def new_match(match: Match) -> Match:
    return start_match(match.players, match.level)


def choose_players(match: Match, players: Players) -> Match:
    return start_match(players, match.level)


def choose_level(match: Match, level: Level) -> Match:
    return start_match(match.players, level)


def frame_duration(frame: Frame, stones: int) -> float:
    """How long a picture of a move stays, in seconds."""
    if frame.kind == "pick":
        return 0.32
    if frame.kind == "drop":
        # Quicker when there are many stones to sow.
        return math.floor(min(260, max(90, 2600 / max(stones, 1))) + 0.5) / 1000
    if frame.kind == "capture":
        return 0.75
    return 0.9


def computer_move(
    rules: ModuleType,
    board: Board,
    player: Player,
    level: Level,
    random: Callable[[], float] = randomness.random,
) -> int | None:
    """The pit the computer sows next, or None if it finds none.

    - Easy: any pit with stones.
    - Medium: one that gives it another turn, else one that captures (see
      choose_move).
    """
    if level == "medium":
        return rules.choose_move(list(board), player, random)
    pits = playable_pits(rules, board, player)
    return pits[int(random() * len(pits))] if pits else None
