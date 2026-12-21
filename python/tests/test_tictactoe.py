import pygame
import pytest

from games.shared import storage
from games.tictactoe import game, saved
from games.tictactoe.app import App
from games.tictactoe import state as play
from games.tictactoe.describe import line_name, square_name
from games.tictactoe.drawing import board_from, draw
from games.tictactoe.model import LINES, OPPONENTS, Score

NO_TALLY = {opponent: Score() for opponent in OPPONENTS}


def start(players=2, level="medium"):
    return play.start_game(players, level, NO_TALLY)


def place_all(state, *squares):
    for square in squares:
        state = play.place(game, state, square)
    return state


def test_x_and_o_take_turns_on_empty_squares_only():
    state = place_all(start(), 4, 0)
    assert draw(state.board) == "O . .\n. X .\n. . ."
    assert state.last_move == 0
    assert play.place(game, state, 4) is state


def test_a_win_counts_for_the_opponent_being_played_and_then_play_stops():
    won = place_all(start(), 0, 3, 1, 4, 2)
    assert game.winner(won.board) == "X"
    assert won.tally["friend"] == Score(x=1)
    assert won.tally["medium"] == Score()
    assert play.place(game, won, 8) is won


def test_draws_and_losses_against_the_computer_count_by_level():
    drawn = place_all(start(1, "hard"), 0, 4, 8, 1, 7, 6, 2, 5, 3)
    assert game.is_full(drawn.board)
    assert drawn.tally["hard"] == Score(draws=1)
    lost = place_all(start(1, "easy"), 0, 4, 1, 2, 8, 6)
    assert lost.tally["easy"] == Score(o=1)


def test_new_games_keep_the_tally():
    won = place_all(start(), 0, 3, 1, 4, 2)
    for after in [play.new_game(won), play.choose_players(won, 1), play.choose_level(won, "easy")]:
        assert after.board == [None] * 9
        assert after.last_move is None
        assert after.tally is won.tally
    assert play.choose_players(won, 1).players == 1
    assert play.choose_level(won, "easy").level == "easy"


def test_a_place_mark_that_returns_no_board_gives_a_clear_error():
    class Broken:
        place_mark = staticmethod(lambda board, square, mark: None)
        next_mark = staticmethod(game.next_mark)
        winner = staticmethod(game.winner)
        is_full = staticmethod(game.is_full)

    with pytest.raises(TypeError, match="place_mark returned None"):
        play.place(Broken, start(), 4)


def test_lit_lines_finds_every_line_with_three_in_a_row():
    assert play.lit_lines(game, board_from("X X X / O O . / . . .")) == [(0, 1, 2)]
    assert play.lit_lines(game, board_from("X X X / O X O / O O X")) == [(0, 1, 2), (0, 4, 8)]
    assert play.lit_lines(game, [None] * 9) == []


def always(value):
    return lambda: value


def test_easy_plays_any_free_square():
    board = board_from("X X . / O O . / . . .")
    assert play.computer_move(game, board, "easy", always(0)) == 2
    assert play.computer_move(game, board, "easy", always(0.99)) == 8


def test_medium_takes_a_win_before_it_blocks():
    board = board_from("X X . / O O . / X . .")
    assert play.computer_move(game, board, "medium", always(0)) == 5


def test_medium_blocks_but_easy_does_not():
    board = board_from("X X . / . O . / . . .")
    assert play.computer_move(game, board, "medium", always(0.99)) == 2
    assert play.computer_move(game, board, "easy", always(0.99)) == 8


def test_hard_answers_a_corner_with_the_center():
    board = board_from("X . . / . . . / . . .")
    assert play.best_squares(game, board, "O") == [4]
    assert play.computer_move(game, board, "hard") == 4


def test_no_move_on_a_full_board():
    board = board_from("X O X / X O O / O X X")
    for level in ["easy", "medium", "hard"]:
        assert play.computer_move(game, board, level) is None


def test_hard_never_loses_whatever_x_does():
    results = set()
    seen = set()

    def explore(board):
        key = tuple(board)
        if key in seen:
            return
        seen.add(key)
        if play.is_over(game, board):
            results.add(game.winner(board) or "draw")
            return
        if game.next_mark(board) == "X":
            for square in game.empty_squares(board):
                explore(game.place_mark(board, square, "X"))
        else:
            win = game.winning_move(board, "O")
            for square in [win] if win is not None else play.best_squares(game, board, "O"):
                explore(game.place_mark(board, square, "O"))

    explore([None] * 9)
    assert results == {"O", "draw"}


def test_names_of_squares_and_lines():
    assert square_name(0) == "top left"
    assert square_name(4) == "center"
    assert [line_name(line) for line in LINES] == [
        "across the top row",
        "across the middle row",
        "across the bottom row",
        "down the left column",
        "down the middle column",
        "down the right column",
        "diagonally from the top left",
        "diagonally from the top right",
    ]


def test_board_from_and_draw_read_each_other():
    drawing = "X O .\n. X .\n. . O"
    assert draw(board_from(drawing)) == drawing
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
    storage.save(saved.TALLY_KEY, {"hard": {"X": 0, "O": 2, "draws": 7}, "easy": {"X": -1, "O": "many", "draws": 1.5}, "friend": "lots"})
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "impossible"})
    assert saved.load_tally() == {**NO_TALLY, "hard": Score(o=2, draws=7)}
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


def test_two_players_play_to_a_win_with_mouse_and_keys(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.players == 2
    for square in (0, 3, 1, 4):
        click(app, app.square_rects()[square].center)
        frame(app, screen)
    assert app.readout() == "O took the center. X’s turn."
    press(app, pygame.K_3, "3")
    frame(app, screen)
    assert game.winner(app.board) == "X"
    assert app.readout() == "X wins! Three across the top row."
    assert app.state.tally["friend"] == Score(x=1)
    assert saved.load_tally()["friend"] == Score(x=1)
    for _ in range(60):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.board == [None] * 9
    assert saved.load_options() == (2, "medium")


def test_the_keyboard_cursor_starts_in_the_center_and_moves(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.cursor == 4
    press(app, pygame.K_UP)
    press(app, pygame.K_UP)
    press(app, pygame.K_LEFT)
    assert app.cursor == 0
    assert app.readout().startswith("Top left: free. ")
    press(app, pygame.K_RETURN)
    assert app.board[0] == "X"


def test_the_computer_answers_after_a_moment_and_can_win(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    frame(app, screen)
    assert app.state.level == "easy"
    while not app.is_over():
        square = game.empty_squares(app.board)[-1]
        click(app, app.square_rects()[square].center)
        frame(app, screen)
        if not app.is_over():
            assert app.readout() == "The computer is thinking…"
            for _ in range(30):
                frame(app, screen)
    score = app.state.tally["easy"]
    assert score.x + score.o + score.draws == 1


def test_a_computer_that_finds_no_square_says_so(screen):
    app = App(learner_rules())
    frame(app, screen)
    click(app, app.square_rects()[4].center)
    for _ in range(30):
        frame(app, screen)
    assert app.readout() == "The computer can’t find a free square."


def learner_rules():
    """The finished functions, except empty_squares, as a learner has it at first."""

    class Rules:
        pass

    for name in ("place_mark", "next_mark", "three_in_a_row", "winner", "is_full", "winning_move", "minimax"):
        setattr(Rules, name, staticmethod(getattr(game, name)))
    Rules.empty_squares = staticmethod(lambda board: [])
    return Rules
