from dataclasses import replace

from games.minesweeper import game
from games.minesweeper import state as play
from games.minesweeper.drawing import board_from, draw
from games.minesweeper.model import LOST, PLAYING, READY, WON, Cell

CENTER = Cell(4, 4)


def playing(drawing: str, best=None):
    """A game in progress on a board drawn as in drawing.py."""
    return replace(play.start_game("beginner", 1, best or {}), board=board_from(drawing), phase=PLAYING, started_at=0.0)


def count(board, test) -> int:
    return sum(1 for squares in board for square in squares if test(square))


def test_create_board_makes_a_square_board_of_covered_squares_without_mines():
    board = play.create_board(9)
    assert len(board) == 9 and all(len(squares) == 9 for squares in board)
    assert count(board, lambda square: square.is_mine or square.is_revealed or square.is_flagged) == 0


def test_lay_mines_puts_mines_on_the_given_cells_only():
    board = play.lay_mines(play.create_board(3), [Cell(2, 0), Cell(0, 1)])
    assert draw(board) == ". . *\n* . .\n. . ."


def test_the_first_reveal_places_the_mines_away_from_the_square_and_opens_an_area():
    for seed in range(50):
        for level in ("beginner", "intermediate"):
            start = play.start_game(level, seed, {})
            size = len(start.board)
            cell = Cell(seed % size, (seed * 7) % size)
            after = play.open_square(game, start, cell, 1.0)
            assert after.phase == PLAYING
            assert after.started_at == 1.0
            assert count(after.board, lambda square: square.is_mine) == (10 if level == "beginner" else 40)
            for near in [cell, *game.neighbors_of(cell, size)]:
                assert not after.board[near.row][near.col].is_mine
            assert game.count_mines_around(after.board, cell) == 0
            assert count(after.board, lambda square: square.is_revealed) > 1


def test_the_same_seed_places_the_same_mines():
    def once():
        return play.open_square(game, play.start_game("beginner", 42, {}), CENTER, 0.0)

    assert draw(once().board) == draw(once().board)


def test_a_flagged_square_does_not_open():
    flagged = play.flag(game, play.start_game("beginner", 1, {}), CENTER)
    assert play.open_square(game, flagged, CENTER, 0.0) is flagged


def test_revealing_opens_more_of_the_board():
    after = play.open_square(game, playing("* . .\n. . .\n. . ."), Cell(1, 0), 0.5)
    assert draw(after.board) == "* 1 .\n. . .\n. . ."
    assert after.phase == PLAYING


def test_a_mine_loses_shows_the_other_mines_and_ignores_further_moves():
    after = play.open_square(game, playing("* . F\n. . f\n* . ."), Cell(0, 2), 3.5)
    assert after.phase == LOST
    assert after.exploded == (Cell(0, 2),)
    assert draw(after.board) == "X . F\n. . f\nX . ."
    assert after.ended_at == 3.5
    assert play.open_square(game, after, Cell(1, 1), 4.0) is after
    assert play.flag(game, after, Cell(1, 1)) is after


def test_revealing_every_safe_square_wins_and_keeps_the_best_time():
    won = play.open_square(game, playing("* 1 0\n1 1 0\n. 0 0"), Cell(0, 2), 12.9)
    assert won.phase == WON
    assert draw(won.board) == "F 1 0\n1 1 0\n0 0 0"
    assert won.best == {"beginner": 12}
    assert won.is_record

    slower = play.open_square(game, playing("* 1 0\n1 1 0\n. 0 0", {"beginner": 10}), Cell(0, 2), 12.9)
    assert slower.best == {"beginner": 10}
    assert not slower.is_record


def test_a_click_on_a_number_chords_and_a_wrong_flag_loses():
    right = play.open_square(game, playing(". . .\n. 1 .\n. . F"), Cell(1, 1), 0.0)
    assert right.phase == WON
    wrong = play.open_square(game, playing("f . .\n. 1 .\n. . *"), Cell(1, 1), 0.0)
    assert wrong.phase == LOST
    assert wrong.exploded == (Cell(2, 2),)


def test_a_click_on_a_number_without_enough_flags_does_nothing():
    start = playing(". . .\n. 1 .\n. . *")
    assert play.open_square(game, start, Cell(1, 1), 0.0) is start


def test_flags_come_and_go_on_covered_squares():
    start = playing("* 1\n. .")
    flagged = play.flag(game, start, Cell(0, 0))
    assert draw(flagged.board) == "F 1\n. ."
    assert draw(play.flag(game, flagged, Cell(0, 0)).board) == "* 1\n. ."
    assert play.flag(game, start, Cell(1, 0)) is start


def test_a_new_game_on_any_level_keeps_the_best_times():
    after = play.new_game(playing("* 1\n. .", {"beginner": 30}), "intermediate", 7)
    assert len(after.board) == 16
    assert after.phase == READY
    assert after.best == {"beginner": 30}


def test_a_whole_game_is_won_by_revealing_every_safe_square():
    state = play.open_square(game, play.start_game("intermediate", 3, {}), CENTER, 0.0)
    for row in range(16):
        for col in range(16):
            if not state.board[row][col].is_mine:
                state = play.open_square(game, state, Cell(col, row), 61.0)
    assert state.phase == WON
    assert state.best == {"intermediate": 61}
    assert count(state.board, lambda square: square.is_flagged) == 40


def test_seconds_between_counts_whole_seconds_from_0_up_to_999():
    assert play.seconds_between(None, 5.0) == 0
    assert play.seconds_between(1.0, 2.999) == 1
    assert play.seconds_between(1.0, 0.5) == 0
    assert play.seconds_between(0.0, 5000.0) == 999
