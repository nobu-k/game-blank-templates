import pygame
import pytest

from games.fourinarow import game, saved
from games.fourinarow import state as play
from games.fourinarow.app import App
from games.fourinarow.describe import line_name
from games.fourinarow.drawing import board_from, draw
from games.fourinarow.model import COLS, OPPONENTS, Cell, LastMove, Score
from games.shared import storage

NO_TALLY = {opponent: Score() for opponent in OPPONENTS}
EMPTY = play.empty_board()
#: Columns to press, from 1, that fill the board without four in a row.
DRAWN = [1, 3, 2, 4, 5, 7, 6] * 6


def start(players=2, level="medium"):
    return play.start_game(players, level, NO_TALLY)


def drop_all(state, *cols):
    for col in cols:
        state = play.drop(game, state, col)
    return state


def test_red_and_yellow_take_turns_and_discs_stack():
    state = drop_all(start(), 3, 3, 2)
    assert draw(state.board).split("\n")[-2:] == [". . . Y . . .", ". . R R . . ."]
    assert state.last_move == LastMove(2, "red")


def test_a_full_column_takes_no_disc():
    state = drop_all(start(), *[0] * 6)
    assert game.lowest_empty_row(state.board, 0) is None
    assert play.drop(game, state, 0) is state


def test_a_win_counts_for_the_opponent_being_played_and_then_play_stops():
    won = drop_all(start(), 0, 0, 1, 1, 2, 2, 3)
    assert game.winner(won.board).disc == "red"
    assert won.tally["friend"] == Score(red=1)
    assert won.tally["medium"] == Score()
    assert play.drop(game, won, 6) is won


def test_the_draw_in_the_try_it_text_is_a_draw():
    drawn = drop_all(start(1, "hard"), *[key - 1 for key in DRAWN])
    assert game.is_full(drawn.board)
    assert game.winner(drawn.board) is None
    assert drawn.tally["hard"] == Score(draws=1)


def test_new_games_keep_the_tally():
    won = drop_all(start(), 0, 0, 1, 1, 2, 2, 3)
    for after in [play.new_game(won), play.choose_players(won, 1), play.choose_level(won, "easy")]:
        assert after.board == EMPTY
        assert after.last_move is None
        assert after.tally is won.tally
    assert play.choose_players(won, 1).players == 1
    assert play.choose_level(won, "easy").level == "easy"


def test_a_drop_disc_that_returns_no_board_gives_a_clear_error():
    class Broken:
        drop_disc = staticmethod(lambda board, col, disc: None)
        next_disc = staticmethod(game.next_disc)
        winner = staticmethod(game.winner)
        is_full = staticmethod(game.is_full)

    with pytest.raises(TypeError, match="drop_disc returned None"):
        play.drop(Broken, start(), 3)


def test_lit_cells_finds_every_cell_in_four_in_a_row():
    five = board_from("R R R R R Y Y / Y Y Y R Y Y R")
    assert play.lit_cells(game, five) == {Cell(col, 4) for col in range(5)}
    assert play.lit_cells(game, EMPTY) == set()


def always(value):
    return lambda: value


def test_easy_plays_any_column_with_room():
    board = board_from("R Y R Y R Y . / Y R Y R Y R . / R Y R Y R Y . / Y R Y R Y R . / R Y R Y R Y . / Y R Y R Y R .")
    assert play.computer_move(game, board, "easy", always(0)) == 6
    board = board_from(". . . R . . .")
    assert play.computer_move(game, board, "easy", always(0)) == 0
    assert play.computer_move(game, board, "easy", always(0.99)) == 6


def test_medium_takes_a_win_before_it_blocks():
    board = board_from(". . . . . . . / Y Y Y . . . . / R R R . . . R")
    assert play.computer_move(game, board, "medium", always(0)) == 3


def test_medium_blocks_but_easy_does_not():
    board = board_from(". . . . . . . / . Y Y . . . . / R R R . . . .")
    assert play.computer_move(game, board, "medium", always(0.99)) == 3
    assert play.computer_move(game, board, "easy", always(0.99)) == 6


def test_hard_starts_in_the_middle():
    assert play.computer_move(game, board_from(". . . R . . ."), "hard") == 3
    assert play.best_columns(game, EMPTY, "red", 2) == ([0, 1, 2, 3, 4, 5, 6], 0)


def test_hard_sees_a_trap_that_medium_misses():
    # Red threatens to get three in a row with room at both ends.
    board = board_from(". . Y . . . . / . . R R . . .")
    assert play.best_columns(game, board, "yellow") == ([1, 4], 0)
    assert play.computer_move(game, board, "hard", always(0)) == 4
    assert play.computer_move(game, board, "medium", always(0)) == 0


def test_hard_blocks_when_every_column_loses():
    board = board_from(". Y Y . . . . / . R R R . . .")
    assert play.best_columns(game, board, "yellow") == ([0, 1, 2, 3, 4, 5, 6], -1)
    assert play.computer_move(game, board, "hard", always(0.99)) == 0


def test_no_move_on_a_full_board():
    board = drop_all(start(), *[key - 1 for key in DRAWN]).board
    for level in ["easy", "medium", "hard"]:
        assert play.computer_move(game, board, level) is None


def test_names_of_lines():
    assert line_name([Cell(col, 5) for col in range(4)]) == "across the bottom row"
    assert line_name([Cell(col, 0) for col in range(4)]) == "across the top row"
    assert line_name([Cell(2, row) for row in range(4)]) == "stacked in column 3"
    assert line_name([Cell(0, 5), Cell(1, 4), Cell(2, 3), Cell(3, 2)]) == "diagonally, up to the right"
    assert line_name([Cell(0, 2), Cell(1, 3), Cell(2, 4), Cell(3, 5)]) == "diagonally, down to the right"
    assert line_name([]) == "in a row"


def test_board_from_and_draw_read_each_other():
    drawing = "\n".join([". . . . . . ."] * 4 + [". Y . . . . .", "R R . . . . ."])
    assert draw(board_from(drawing)) == drawing
    assert board_from(". Y . . . . . / R R . . . . .") == board_from(drawing)
    assert board_from("") == EMPTY
    assert draw(None) == "None"


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_starts_from_zero(store):
    assert saved.load_tally() == NO_TALLY
    assert saved.load_options() == (1, "medium")


def test_saved_keeps_what_makes_sense_and_drops_the_rest(store):
    storage.save(saved.TALLY_KEY, {"hard": {"red": 0, "yellow": 2, "draws": 7}, "easy": {"red": -1, "yellow": "many", "draws": 1.5}, "friend": "lots"})
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "impossible"})
    assert saved.load_tally() == {**NO_TALLY, "hard": Score(yellow=2, draws=7)}
    assert saved.load_options() == (2, "medium")


def test_saved_reads_back_what_it_saved(store):
    tally = {**NO_TALLY, "medium": Score(3, 1, 2)}
    saved.save_tally(tally)
    saved.save_options(2, "hard")
    assert saved.load_tally() == tally
    assert saved.load_options() == (2, "hard")


# The game on the screen, driven by events as a player would.


@pytest.fixture
def screen(store, monkeypatch):
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    yield pygame.Surface((1040, 760))
    pygame.display.quit()


def frame(app, surface, seconds=1 / 60):
    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def click(app, pos):
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(0, 0, 0)))
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))


def press(app, key, char=""):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode=char, scancode=0))


def column_top(app, col):
    """A point in the column, in the top row's space, away from where discs land."""
    return app.space_rect(col, 0).center


def test_two_players_play_to_a_win_with_mouse_and_keys(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.players == 2
    assert app.readout() == "Red begins, with round discs. Yellow plays the square ones."
    for col in (0, 0, 1, 1, 2):
        click(app, column_top(app, col))
        frame(app, screen)
    assert app.readout() == "Red dropped a disc into column 3. Yellow’s turn."
    press(app, pygame.K_2, "2")
    frame(app, screen)
    press(app, pygame.K_4, "4")
    frame(app, screen)
    assert game.winner(app.board).disc == "red"
    assert app.readout() == "Red wins! Four across the bottom row."
    assert app.state.tally["friend"] == Score(red=1)
    assert saved.load_tally()["friend"] == Score(red=1)
    assert not app.result_shows()
    for _ in range(65):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.board == EMPTY
    assert saved.load_options() == (2, "medium")


def test_the_keyboard_cursor_starts_in_the_middle_and_moves(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.cursor == 3
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_END)
    press(app, pygame.K_RIGHT)
    assert app.cursor == COLS - 1
    press(app, pygame.K_HOME)
    press(app, pygame.K_LEFT)
    assert app.cursor == 0
    assert app.readout().startswith("Column 1. ")
    press(app, pygame.K_RETURN)
    assert app.board[5][0] == "red"
    # Moving the mouse over the board puts the keyboard cursor away.
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=column_top(app, 4), rel=(0, 0), buttons=(0, 0, 0)))
    assert app.cursor is None
    assert app.hovered == 4


def test_a_full_column_says_so_and_takes_no_disc(screen):
    app = App(game)
    app.choose_players(2)
    frame(app, screen)
    for _ in range(6):
        press(app, pygame.K_5, "5")
        frame(app, screen)
    press(app, pygame.K_5, "5")
    assert sum(disc is not None for row in app.board for disc in row) == 6
    assert app.readout().startswith("Column 5 is full. ")


def test_the_computer_answers_after_a_moment_and_the_game_ends(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    frame(app, screen)
    assert app.state.level == "easy"
    while not app.is_over():
        col = game.valid_columns(app.board)[-1]
        click(app, column_top(app, col))
        frame(app, screen)
        if not app.is_over():
            assert app.readout() == "The computer is thinking…"
            for _ in range(35):
                frame(app, screen)
    score = app.state.tally["easy"]
    assert score.red + score.yellow + score.draws == 1


def test_hard_plays_quickly_enough(screen):
    import time

    app = App(game)
    app.choose_level("hard")
    frame(app, screen)
    for col in (3, 2, 4):
        while app.is_computers_turn():
            frame(app, screen, 0.1)
        click(app, column_top(app, col))
        started = time.perf_counter()
        frame(app, screen)
        assert time.perf_counter() - started < 1.0


def test_level_buttons_do_nothing_with_two_players(screen):
    app = App(game)
    app.choose_players(2)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    assert app.state.level == "medium"


def test_a_computer_that_finds_no_column_says_so(screen):
    app = App(learner_rules(valid_columns=lambda board: []))
    frame(app, screen)
    click(app, column_top(app, 3))
    for _ in range(40):
        frame(app, screen)
    assert app.readout() == "The computer can’t find a free column."


def test_the_game_runs_on_starters(screen):
    from learn import fourinarow as starters

    app = App(starters)
    for _ in range(3):
        frame(app, screen)
    click(app, column_top(app, 3))
    frame(app, screen)
    assert app.board == EMPTY
    assert app.landings() == [0] * COLS


def learner_rules(**changed):
    """The finished functions, with some swapped for a learner's."""

    class Rules:
        pass

    for name in ("lowest_empty_row", "drop_disc", "next_disc", "valid_columns", "line_of_four", "winner", "is_full", "winning_column", "minimax"):
        setattr(Rules, name, staticmethod(changed.get(name, getattr(game, name))))
    return Rules
