import pygame
import pytest

from games.flood import game
from games.flood import state as play
from games.flood.app import App, load_best, save_best
from games.flood.drawing import board_from, draw
from games.flood.model import COLORS, MOVE_LIMITS, SIZES, Cell, LastMove
from games.shared import storage


def seeded(seed: int):
    """Random numbers that come out the same in every run."""
    state = {"value": seed}

    def random() -> float:
        state["value"] = (state["value"] * 1664525 + 1013904223) % 4294967296
        return state["value"] / 4294967296

    return random


SMALL = board_from("""
0 1 2
1 1 2
2 2 2
""")


def start(best=None):
    return play.start_game(14, SMALL, {} if best is None else best)


def pick(state, color):
    return play.pick(game, state, color)


@pytest.mark.parametrize("size", SIZES)
def test_create_board_makes_square_boards_with_every_color(size):
    board = play.create_board(game, size, seeded(size))
    assert len(board) == size
    assert all(len(squares) == size for squares in board)
    assert {color for squares in board for color in squares} == set(range(COLORS))


def test_floods_the_region_with_the_color_picked():
    after = pick(start(), 1)
    assert draw(after.board) == "1 1 2\n1 1 2\n2 2 2"
    assert after.moves == 1
    assert after.last == LastMove(1, 3)
    assert draw(SMALL) == "0 1 2\n1 1 2\n2 2 2"


def test_picks_the_color_of_a_square_that_was_clicked():
    after = play.pick_at(game, start(), Cell(2, 2))
    assert draw(after.board) == "2 1 2\n1 1 2\n2 2 2"
    assert after.last == LastMove(2, 0)


def test_ignores_picks_that_would_change_nothing():
    state = start()
    assert pick(state, 0) is state
    assert pick(state, 6) is state
    assert pick(state, -1) is state
    assert pick(state, True) is state
    assert play.pick_at(game, state, Cell(3, 0)) is state
    assert play.pick_at(game, state, Cell(-1, 0)) is state


def test_wins_when_the_board_is_one_color_and_keeps_the_fewest_moves():
    won = pick(pick(start(), 1), 2)
    assert game.is_one_color(won.board)
    assert won.is_record
    assert won.best == {14: 2}
    assert pick(won, 0) is won
    assert play.show_hint(game, won) is won

    slower = pick(pick(pick(start(won.best), 2), 1), 2)
    assert game.is_one_color(slower.board)
    assert not slower.is_record
    assert slower.best == {14: 2}


def test_ends_the_game_when_the_moves_run_out():
    state = play.start_game(10, play.create_board(game, 10, seeded(5)), {})
    for move in range(MOVE_LIMITS[10]):
        assert not play.is_over(game, state)
        state = pick(state, 4 if move % 2 == 0 else 5)
    assert not game.is_one_color(state.board)
    assert play.is_lost(game, state)
    assert pick(state, 0) is state


def test_marks_the_best_color_as_a_hint_until_the_next_move():
    hinted = play.show_hint(game, start())
    assert hinted.hint == 1
    assert pick(hinted, 2).hint is None


def test_restarts_the_same_board_and_keeps_the_best():
    played = pick(play.start_game(14, SMALL, {10: 7}), 2)
    restarted = play.restart(played)
    assert restarted.board is SMALL
    assert restarted.moves == 0
    assert restarted.best == {10: 7}


def test_starts_a_new_game_of_another_size_without_losing_the_best():
    won = pick(pick(start(), 1), 2)
    after = play.new_game(game, won, 18, seeded(3))
    assert after.size == 18 and len(after.board) == 18
    assert after.moves == 0 and after.hint is None
    assert after.best == {14: 2}


@pytest.mark.parametrize("size", SIZES)
def test_following_the_hints_fills_boards(size):
    random = seeded(size * 11)
    wins = 0
    for _ in range(4):
        board = play.create_board(game, size, random)
        moves = 0
        while not game.is_one_color(board):
            grown = pick(play.start_game(size, board, {}), game.best_color(board))
            assert len(game.region(grown.board)) > len(game.region(board))
            board = grown.board
            moves += 1
        wins += moves <= MOVE_LIMITS[size]
    # The hint is greedy: often good enough, not always.
    assert wins > 0


def test_region_reaches_every_square_of_the_largest_board():
    # A one-color board makes the deepest recursion: 324 calls inside each other.
    board = [[3] * 18 for _ in range(18)]
    assert len(game.region(board)) == 18 * 18
    assert game.region_size_after(board, 0) == 18 * 18
    stripes = [[(col + row) // 2 % 2 for col in range(18)] for row in range(18)]
    assert game.region_size_after(stripes, 1) == len(game.region(game.recolor(stripes, game.region(stripes), 1)))


def test_best_moves_load_only_whole_numbers_above_0(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    storage.save("flood.best", {"10": 15, "14": "twenty", "18": 2.5, "12": 4})
    assert load_best() == {10: 15}
    save_best({18: 30})
    assert load_best() == {18: 30}


def test_best_moves_start_empty_when_nothing_was_saved(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    assert load_best() == {}


# The game on the screen, driven by events as a player would.


@pytest.fixture
def screen(tmp_path, monkeypatch):
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.display.init()
    pygame.font.init()
    yield pygame.Surface((1040, 760))
    pygame.display.quit()


def frame(app, surface, seconds=1 / 60):
    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def move(app, pos):
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(0, 0, 0)))


def click(app, pos):
    move(app, pos)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))


def press(app, key):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode="", scancode=0))


def test_a_whole_game_with_mouse_and_keys(screen):
    app = App(game)
    app.state = play.start_game(10, board_from("\n".join(" ".join(str((col + row) // 2 % 6) for col in range(10)) for row in range(10))), {})
    frame(app, screen)
    assert app.readout() == "Fill the board with one color in 19 moves. Your region has 3 of 100 squares."
    move(app, app.palette_rects[1].center)
    frame(app, screen)
    assert app.readout() == "Yellow: your region would grow to 10 of 100 squares (+7)."
    click(app, app.palette_rects[1].center)
    frame(app, screen)
    assert app.state.moves == 1
    assert app.readout() == "Yellow: 7 squares joined. Your region has 10 of 100 squares."
    move(app, (0, 0))
    press(app, pygame.K_3)
    frame(app, screen)
    assert app.readout() == "Blue: 11 squares joined. Your region has 21 of 100 squares."
    move(app, app.cell_center(Cell(0, 0)))
    frame(app, screen)
    assert app.readout() == "Blue: 11 squares joined. Your region has 21 of 100 squares."
    move(app, app.cell_center(Cell(9, 3)))
    frame(app, screen)
    assert app.readout() == "Red: no squares would join your region."
    click(app, app.cell_center(Cell(6, 0)))
    frame(app, screen)
    assert app.state.last == LastMove(3, 15)
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_RIGHT)
    frame(app, screen)
    assert app.cursor() == Cell(1, 0)
    press(app, pygame.K_DOWN)
    frame(app, screen)
    assert app.cursor() == Cell(1, 1)
    assert app.readout() == "Green: 15 squares joined. Your region has 36 of 100 squares."
    click(app, app.hint_button.rect.center)
    frame(app, screen)
    assert app.state.hint == game.best_color(app.state.board)
    while not game.is_one_color(app.state.board):
        press(app, pygame.K_1 + game.best_color(app.state.board))
        frame(app, screen)
    assert app.readout().startswith("The whole board is ")
    assert app.state.best == {10: app.state.moves}
    assert load_best() == {10: app.state.moves}
    assert not app.result_shows()
    for _ in range(40):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.result_new_button.rect.center)
    frame(app, screen)
    assert app.state.moves == 0 and app.state.size == 10


def test_running_out_offers_try_again_and_the_size_buttons_start_new_games(screen):
    app = App(game)
    app.state = play.start_game(10, play.create_board(game, 10, seeded(5)), {})
    first = app.state.board
    frame(app, screen)
    for move_number in range(MOVE_LIMITS[10]):
        press(app, pygame.K_5 if move_number % 2 == 0 else pygame.K_6)
        frame(app, screen)
    assert app.is_lost()
    assert app.readout().startswith("No moves left. Your region has ")
    for _ in range(40):
        frame(app, screen)
    click(app, app.try_again_button.rect.center)
    frame(app, screen)
    assert app.state.board is first and app.state.moves == 0
    click(app, app.size_buttons[2].rect.center)
    frame(app, screen)
    assert app.state.size == 18 and len(app.state.board) == 18


def test_the_app_runs_on_the_starters(screen):
    import learn.flood as starters

    app = App(starters)
    frame(app, screen)
    for key in [pygame.K_2, pygame.K_RIGHT, pygame.K_RETURN, pygame.K_h, pygame.K_n]:
        press(app, key)
        frame(app, screen)
    click(app, app.cell_center(Cell(3, 3)))
    click(app, app.size_buttons[0].rect.center)
    for _ in range(40):
        frame(app, screen)
    assert app.state.size == 10
