import pytest

from games.lightsout import game
from games.lightsout import state as play
from games.lightsout.app import load_best, save_best
from games.lightsout.drawing import board_from, draw
from games.lightsout.model import SIZES, Cell
from games.shared import storage


def seeded(seed: int):
    """Random numbers that come out the same in every run."""
    state = {"value": seed}

    def random() -> float:
        state["value"] = (state["value"] * 1664525 + 1013904223) % 4294967296
        return state["value"] / 4294967296

    return random


PLUS = board_from("""
. # .
# # #
. # .
""")
MIDDLE = Cell(1, 1)


def press_at(state, cell):
    return play.press_light(game, state, cell)


@pytest.mark.parametrize("size", SIZES)
def test_create_puzzle_makes_puzzles_with_lights_on(size):
    random = seeded(size)
    for _ in range(50):
        board = play.create_puzzle(game, size, random)
        assert len(board) == size
        assert all(len(row) == size for row in board)
        assert game.count_lit(board) > 0


def test_create_puzzle_tries_again_when_the_random_presses_cancel_out():
    # Twelve zeros press the top left light six times: a dark board.
    rest = seeded(1)
    calls = {"count": 0}

    def random():
        calls["count"] += 1
        return 0 if calls["count"] <= 12 else rest()

    assert game.count_lit(play.create_puzzle(game, 3, random)) > 0


@pytest.mark.parametrize("size", SIZES)
def test_hint_for_solves_any_puzzle_in_at_most_three_hints(size):
    random = seeded(size * 7)
    for _ in range(200):
        board = play.create_puzzle(game, size, random)
        hints = 0
        while not game.is_solved(board):
            assert hints < 3
            cells = play.hint_for(game, board).cells
            assert len(cells) > 0
            board = play.press_all(game, board, cells)
            hints += 1


def test_hint_for_marks_lights_in_the_top_row_once_only_the_bottom_row_is_lit():
    board = board_from("""
. . . . .
. . . . .
. . . . .
. . . . .
# . . . #
""")
    hint = play.hint_for(game, board)
    assert hint.is_top_row
    assert draw(board, hint.cells) == "x x . . .\n. . . . .\n. . . . .\n. . . . .\n# . . . #"


def test_hint_for_marks_nothing_on_a_dark_board():
    assert play.hint_for(game, play.press_all(game, PLUS, [MIDDLE])).cells == ()


def test_counts_presses_and_records_the_fewest_when_every_light_is_off():
    solved = press_at(play.start_game(3, PLUS, {}), MIDDLE)
    assert game.is_solved(solved.board)
    assert solved.presses == 1
    assert solved.is_record
    assert solved.best == {3: 1}


def test_keeps_a_best_that_took_fewer_presses():
    state = play.start_game(3, PLUS, {3: 1, 5: 9})
    state = press_at(state, Cell(0, 0))
    state = press_at(state, Cell(0, 0))
    state = press_at(state, MIDDLE)
    assert state.presses == 3
    assert game.is_solved(state.board)
    assert not state.is_record
    assert state.best == {3: 1, 5: 9}


def test_ignores_presses_off_the_board_and_after_the_win():
    start = play.start_game(3, PLUS, {})
    assert press_at(start, Cell(3, 0)) is start
    solved = press_at(start, MIDDLE)
    assert press_at(solved, MIDDLE) is solved


def test_keeps_the_rest_of_a_hint_while_its_marked_lights_are_pressed():
    board = board_from("# . .\n. . .\n. . .")
    hinted = play.show_hint(game, play.start_game(3, board, {}))
    assert len(hinted.hint.cells) == 3

    marked = press_at(hinted, Cell(1, 2))
    assert len(marked.hint.cells) == 2
    assert press_at(marked, Cell(2, 0)).hint is None

    done = press_at(press_at(marked, Cell(0, 1)), Cell(0, 2))
    assert done.hint is None
    assert draw(done.board) == ". . .\n. . .\n# . #"


def test_restarts_the_same_puzzle_and_keeps_the_best():
    played = press_at(play.start_game(3, PLUS, {4: 7}), Cell(2, 2))
    assert played.presses == 1
    restarted = play.restart(played)
    assert restarted.board is PLUS
    assert restarted.presses == 0
    assert restarted.best == {4: 7}


def test_starts_a_new_game_of_another_size_without_losing_the_best():
    solved = press_at(play.start_game(3, PLUS, {}), MIDDLE)
    following = play.new_game(game, solved, 5, seeded(3))
    assert (following.size, len(following.board), following.presses, following.hint) == (5, 5, 0, None)
    assert following.best == {3: 1}


def test_best_presses_load_only_whole_numbers_above_0(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    storage.save("lightsout.best", {"3": 4, "4": "seven", "5": 2.5})
    assert load_best() == {3: 4}
    save_best({5: 9})
    assert load_best() == {5: 9}


def test_best_presses_start_empty_when_nothing_was_saved(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "missing" / "python.json")
    assert load_best() == {}
