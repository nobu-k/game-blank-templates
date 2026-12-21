import random

import pygame
import pytest

from games.reversi import game, saved
from games.reversi import state as play
from games.reversi.app import App
from games.reversi.drawing import board_from, draw
from games.reversi.model import Cell, Move
from games.shared import storage

TWO_PLAYERS = (2, "medium")


def place_all(state, *cells):
    for cell in cells:
        state = play.place(game, state, Cell(*cell))
    return state


def play_out(levels, random_number):
    """Plays a whole game between two computer levels, and returns the end."""
    board = play.start_board()
    turn = "yellow"
    moves = 0
    while turn is not None:
        move = play.computer_move(game, board, turn, levels[turn], random_number)
        assert move is not None, f"{turn} found no move"
        assert play.is_legal(game, board, move, turn)
        board = play.play_move(game, board, move, turn)
        turn = game.next_player(board, turn)
        moves += 1
        assert moves <= 60
    return board, moves


#: Yellow plays Cell(0, 0), and then purple has no move left.
BEFORE_PASS = board_from("""
. P Y . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . P
. . . . . . . Y
""")


def test_start_game_puts_two_discs_of_each_player_in_the_middle_yellow_to_move():
    state = play.start_game(*TWO_PLAYERS)
    assert draw(state.board).split("\n")[3:5] == [". . . P Y . . .", ". . . Y P . . ."]
    assert game.count_discs(state.board) == {"yellow": 2, "purple": 2}
    assert state.turn == "yellow"
    assert state.last_move is None


def test_place_flips_what_it_traps_and_hands_over_the_turn():
    after = place_all(play.start_game(*TWO_PLAYERS), (2, 3))
    assert draw(after.board).split("\n")[3] == ". . Y Y Y . . ."
    assert after.turn == "purple"
    assert after.last_move == Move("yellow", Cell(2, 3), (Cell(3, 3),))
    assert after.passed is None


def test_place_refuses_squares_that_are_taken_or_flip_nothing():
    start = play.start_game(*TWO_PLAYERS)
    for cell in [(3, 3), (0, 0), (9, 9), (-1, 0)]:
        assert play.place(game, start, Cell(*cell)) is start


def test_a_player_without_a_move_passes_and_the_game_ends_when_nobody_can_move():
    state = play.start_game(*TWO_PLAYERS)
    state = play.GameState(state.players, state.level, BEFORE_PASS, "yellow", None, None)
    passed = place_all(state, (0, 0))
    assert game.legal_moves(passed.board, "purple") == []
    assert passed.turn == "yellow"
    assert passed.passed == "purple"

    over = place_all(passed, (7, 5))
    assert over.turn is None
    assert game.count_discs(over.board) == {"yellow": 6, "purple": 0}
    assert play.place(game, over, Cell(4, 4)) is over


def test_new_games_and_new_options_start_over():
    played = place_all(play.start_game(*TWO_PLAYERS), (2, 3))
    for after in [play.new_game(played), play.choose_players(played, 1), play.choose_level(played, "hard")]:
        assert after.board == play.start_board()
        assert after.turn == "yellow"
        assert after.last_move is None
    assert play.choose_players(played, 1).players == 1
    assert play.choose_level(played, "hard").level == "hard"


def always(value):
    return lambda: value


def test_easy_plays_any_legal_move():
    board = play.start_board()
    assert play.computer_move(game, board, "purple", "easy", always(0)) == Cell(4, 2)
    assert play.computer_move(game, board, "purple", "easy", always(0.99)) == Cell(3, 5)


def test_medium_flips_the_most_discs():
    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . Y P . . . . .
    . . . . . . . .
    . . . . . . . .
    . P P P Y . . .
    . . . . . . . .
    """)
    assert play.computer_move(game, board, "yellow", "medium") == Cell(0, 6)


def test_hard_takes_a_corner_where_medium_flips_more():
    board = board_from("""
    . P Y . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . P P P Y .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    """)
    assert play.computer_move(game, board, "yellow", "medium") == Cell(2, 3)
    assert play.computer_move(game, board, "yellow", "hard") == Cell(0, 0)


def test_hard_stays_off_the_squares_next_to_a_corner():
    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . P . . . . .
    . . . Y . . . .
    . . . . P P . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    """)
    assert play.computer_move(game, board, "yellow", "medium") == Cell(1, 1)
    assert play.computer_move(game, board, "yellow", "hard") == Cell(5, 5)


def test_no_move_when_there_is_none():
    board = board_from("""
    Y Y Y . . . . .
    Y P Y . . . . .
    Y Y Y . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    """)
    for level in ["easy", "medium", "hard"]:
        assert play.computer_move(game, board, "yellow", level) is None


def test_whole_games_play_to_the_end_at_every_level():
    numbers = random.Random(7)
    for yellow in ["easy", "medium", "hard"]:
        for purple in ["easy", "medium", "hard"]:
            board, moves = play_out({"yellow": yellow, "purple": purple}, numbers.random)
            counts = game.count_discs(board)
            assert counts["yellow"] + counts["purple"] == 4 + moves <= 64


def test_hard_wins_most_games_against_easy_and_medium():
    numbers = random.Random(42)
    for purple in ["easy", "medium"]:
        wins = 0
        for _ in range(20):
            board, _ = play_out({"yellow": "hard", "purple": purple}, numbers.random)
            counts = game.count_discs(board)
            wins += counts["yellow"] > counts["purple"]
        assert wins >= 14


def test_position_score_adds_up_one_players_squares_and_takes_away_the_others():
    board = board_from("""
    Y P . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    P . . Y . . . .
    """)
    values = play.square_values(game)
    assert play.position_score(values, board, "yellow") == 10 + 1 - (-2 + 10)
    assert play.position_score(values, board, "purple") == -3


def test_is_on_board_knows_the_edges():
    assert play.is_on_board(Cell(0, 7))
    assert not play.is_on_board(Cell(8, 0))
    assert not play.is_on_board(Cell(0, -1))


def test_board_from_and_draw_read_each_other_with_marks():
    drawing = ". Y\nP ."
    assert draw(board_from(drawing)) == drawing
    assert draw(board_from(drawing), [("*", [Cell(0, 0)])]) == "* Y\nP ."
    assert draw(None) == "None"
    assert draw([[None, 3], "row"], [("*", [None, 7])]) == ". 3\n'row'"


class Learner:
    """The finished functions, with some of them swapped for a learner's."""

    def __init__(self, **swapped):
        for name in ("piece_at", "next_cell", "place_discs", "flips_in_direction", "flips_for", "legal_moves",
                     "count_discs", "next_player", "most_flips", "square_value"):
            setattr(self, name, swapped.get(name, getattr(game, name)))


def test_what_a_learners_function_returns_is_checked_with_a_clear_message():
    start = play.start_game(*TWO_PLAYERS)
    with pytest.raises(TypeError, match="place_discs returned None instead of a board of 8 rows of 8 squares"):
        play.place(Learner(place_discs=lambda board, cells, player: None), start, Cell(2, 3))
    with pytest.raises(TypeError, match="flips_for returned None instead of a list of cells"):
        play.place(Learner(flips_for=lambda board, cell, player: None), start, Cell(2, 3))
    with pytest.raises(TypeError, match="next_player returned 'Y'"):
        play.place(Learner(next_player=lambda board, player: "Y"), start, Cell(2, 3))


def test_the_computer_leaves_out_moves_off_the_board():
    wild = Learner(legal_moves=lambda board, player: [Cell(8, 3), Cell(-1, 0)])
    for level in ["easy", "hard"]:
        assert play.computer_move(wild, play.start_board(), "yellow", level, always(0)) is None


def test_a_place_discs_that_changes_the_board_it_gets_still_works():
    def in_place(board, cells, player):
        for col, row in cells:
            board[row][col] = player
        return board

    start = play.start_game(*TWO_PLAYERS)
    after = play.place(Learner(place_discs=in_place), start, Cell(2, 3))
    assert draw(after.board).split("\n")[3] == ". . Y Y Y . . ."
    assert start.board == play.start_board()


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_starts_with_one_player_on_medium(store):
    assert saved.load_options() == (1, "medium")


def test_saved_keeps_what_makes_sense_and_drops_the_rest(store):
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "impossible"})
    assert saved.load_options() == (2, "medium")
    storage.save(saved.OPTIONS_KEY, "lots")
    assert saved.load_options() == (1, "medium")


def test_saved_reads_back_what_it_saved(store):
    saved.save_options(1, "hard")
    assert saved.load_options() == (1, "hard")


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


def click_cell(app, cell):
    click(app, app.square_rect(Cell(*cell)).center)


def press(app, key):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode="", scancode=0))


def test_two_players_play_a_whole_game_with_the_mouse(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.players == 2
    assert app.readout() == "Yellow goes first. The dots show where you can play."
    click_cell(app, (2, 3))
    frame(app, screen)
    assert app.readout() == "Yellow flipped 1 disc. Purple’s turn."
    numbers = random.Random(5)
    while app.state.turn is not None:
        move = numbers.choice(game.legal_moves(app.board, app.state.turn))
        click_cell(app, move)
        frame(app, screen)
    counts = game.count_discs(app.board)
    assert app.readout().startswith(app.title())
    assert f"{counts['yellow']} to {counts['purple']}" in app.readout()
    for _ in range(60):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.board == play.start_board()
    assert saved.load_options() == (2, "medium")


def test_the_keyboard_cursor_starts_on_the_first_move_and_moves(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.cursor == Cell(3, 2)
    assert app.readout().startswith("Row 3, column 4: flips 1 disc. ")
    press(app, pygame.K_DOWN)
    assert app.cursor == Cell(3, 3)
    assert app.readout().startswith("Row 4, column 4: purple disc. ")
    press(app, pygame.K_UP)
    press(app, pygame.K_RETURN)
    assert app.board[2][3] == "yellow"
    for _ in range(8):
        press(app, pygame.K_UP)
    assert app.cursor == Cell(3, 0)


def test_the_computer_answers_after_a_moment(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[2].rect.center)
    frame(app, screen)
    assert app.state.level == "hard"
    click_cell(app, (2, 3))
    frame(app, screen)
    assert app.state.turn == "purple"
    assert app.readout() == "You flipped 1 disc. The computer is thinking…"
    for _ in range(50):
        frame(app, screen)
    assert app.state.turn == "yellow"
    assert app.state.last_move.player == "purple"
    assert app.readout() == "The computer flipped 1 disc. Your turn."


def test_level_buttons_do_nothing_with_two_players(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    frame(app, screen)
    assert app.state.level == "medium"


def test_a_computer_without_a_move_says_so_when_nobody_passes_yet(screen):
    app = App(Learner(next_player=lambda board, player: "purple" if player == "yellow" else "yellow"))
    app.state = play.GameState(1, "medium", BEFORE_PASS, "yellow", None, None)
    frame(app, screen)
    click_cell(app, (0, 0))
    for _ in range(50):
        frame(app, screen)
    assert app.readout() == "You flipped 1 disc. The computer has no move."


def test_the_starters_run_without_crashing(screen):
    import learn.reversi as starters

    app = App(starters)
    frame(app, screen)
    assert app.readout() == "You play yellow and go first. The dots show where you can play."
    assert len(app.view().moves) == 64
    click_cell(app, (0, 0))
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_RETURN)
    for _ in range(50):
        frame(app, screen)
    assert app.board == play.start_board()
