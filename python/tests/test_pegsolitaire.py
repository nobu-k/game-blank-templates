import os

import pytest

from games.pegsolitaire import game
from games.pegsolitaire import state as play
from games.pegsolitaire.drawing import board_from, draw
from games.pegsolitaire.model import CENTER, Cell

#: 31 jumps that leave one peg, in the center.
SOLUTION = [
    ((3, 1), (3, 3)), ((1, 2), (3, 2)), ((2, 4), (2, 2)), ((0, 4), (2, 4)), ((3, 4), (1, 4)), ((2, 1), (2, 3)),
    ((5, 4), (3, 4)), ((4, 6), (4, 4)), ((3, 4), (5, 4)), ((6, 4), (4, 4)), ((4, 3), (4, 5)), ((0, 2), (0, 4)),
    ((0, 4), (2, 4)), ((2, 4), (2, 2)), ((4, 1), (4, 3)), ((4, 3), (2, 3)), ((6, 2), (4, 2)), ((2, 3), (2, 1)),
    ((2, 6), (4, 6)), ((4, 6), (4, 4)), ((2, 5), (4, 5)), ((4, 5), (4, 3)), ((4, 3), (4, 1)), ((4, 0), (4, 2)),
    ((6, 3), (4, 3)), ((4, 3), (4, 1)), ((2, 0), (4, 0)), ((4, 0), (4, 2)), ((4, 2), (2, 2)), ((2, 1), (2, 3)),
    ((1, 3), (3, 3)),
]

START = """
      o o o
      o o o
  o o o o o o o
  o o o . o o o
  o o o o o o o
      o o o
      o o o
"""


def test_the_board_starts_as_a_cross_with_an_empty_center():
    board = play.create_board(game)
    assert board == board_from(START)
    assert game.pegs_left(board) == 32
    assert not game.peg_at(board, CENTER)


def test_drawing_reads_back_what_it_draws():
    board = board_from(START)
    assert board_from(draw(board)) == board
    assert draw(board, [Cell(3, 3)]).split("\n")[3] == "o o o x o o o"


def test_a_whole_game_ends_with_one_peg_in_the_center_and_a_record():
    state = play.start_game(game, None)
    for start, to in SOLUTION:
        assert game.any_jump_left(play.current_board(state))
        state = play.try_jump(game, state, Cell(*start), Cell(*to))
    board = play.current_board(state)
    assert game.pegs_left(board) == 1 and game.peg_at(board, CENTER)
    assert len(state.history) == 32
    assert not game.any_jump_left(board)
    assert state.is_record and state.best == 1 and state.picked is None
    assert game.rating_for(1, True) == "Perfect!"


def test_a_worse_game_keeps_the_best():
    state = play.start_game(game, 1)
    for start, to in SOLUTION:
        state = play.try_jump(game, state, Cell(*start), Cell(*to))
    assert not state.is_record and state.best == 1


def test_picking_jumping_and_letting_go():
    state = play.start_game(game, None)
    picked = play.pick(game, state, Cell(3, 1))
    assert picked.picked == Cell(3, 1)
    assert play.pick(game, picked, Cell(3, 1)) is picked
    # Another peg is picked instead; an empty hole it can't reach lets go.
    assert play.pick(game, picked, Cell(5, 3)).picked == Cell(5, 3)
    jumped = play.pick(game, picked, Cell(3, 3))
    assert len(jumped.history) == 2
    assert not game.peg_at(play.current_board(jumped), Cell(3, 2))
    assert play.pick(game, jumped, Cell(3, 1)).picked is None
    assert play.let_go(picked).picked is None


def test_a_peg_that_can_jump_again_stays_picked():
    board = board_from("""
      . . .
      . . .
  . . . . . . .
  o o . o . . .
  . . . . . . .
      . . .
      . . .
""")
    state = play.GameState((board,), None, None, False)
    state = play.try_jump(game, state, Cell(0, 3), Cell(2, 3))
    assert state.picked == Cell(2, 3)
    state = play.try_jump(game, state, Cell(2, 3), Cell(4, 3))
    assert state.picked is None and state.best == 1 and state.is_record


def test_undo_and_restart():
    state = play.start_game(game, 5)
    for start, to in SOLUTION[:3]:
        state = play.try_jump(game, state, Cell(*start), Cell(*to))
    back = play.undo(game, state)
    assert back.history == state.history[:3]
    assert play.undo(game, play.start_game(game, 5)).history == play.start_game(game, 5).history
    restarted = play.restart(state)
    assert restarted.history == state.history[:1] and restarted.best == 5


def test_best_pegs_load_only_whole_numbers_above_0(tmp_path, monkeypatch):
    from games.pegsolitaire.app import load_best, save_best
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    assert load_best() is None
    for wrong in ["seven", 2.5, 0, True]:
        storage.save("pegsolitaire.best", wrong)
        assert load_best() is None
    save_best(3)
    assert load_best() == 3


@pytest.fixture
def app(tmp_path, monkeypatch):
    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    import pygame

    from games.pegsolitaire.app import App
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    return app, surface


def center_of(app, col, row):
    rect = app.board_rect
    size = rect.width / 7
    return (int(rect.x + (col + 0.5) * size), int(rect.y + (row + 0.5) * size))


def frame(app, surface, seconds=1 / 60):
    import pygame

    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def mouse(kind, pos):
    import pygame

    types = {"down": pygame.MOUSEBUTTONDOWN, "up": pygame.MOUSEBUTTONUP}
    if kind == "move":
        return pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(1, 0, 0))
    return pygame.event.Event(types[kind], pos=pos, button=1)


def click(app, surface, col, row):
    pos = center_of(app, col, row)
    for kind in ["move", "down", "up"]:
        app.handle_event(mouse(kind, pos))
    frame(app, surface)


def test_the_app_plays_a_whole_game_with_clicks_and_remembers_the_best(app):
    from games.pegsolitaire.app import load_best

    app, surface = app
    for start, to in SOLUTION:
        click(app, surface, *start)
        assert app.state.picked == Cell(*start)
        click(app, surface, *to)
    assert app.is_over()
    assert load_best() == 1
    for _ in range(40):
        frame(app, surface)
    assert app.result_shown()
    app.handle_event(mouse("down", app.result_button.rect.center))
    assert len(app.state.history) == 1 and app.state.best == 1


def test_a_peg_can_be_dragged_to_a_hole(app):
    app, surface = app
    start, over, to = center_of(app, 3, 5), center_of(app, 3, 4), center_of(app, 3, 3)
    app.handle_event(mouse("down", start))
    app.handle_event(mouse("move", over))
    assert app.drag is not None and app.state.picked == Cell(3, 5)
    app.handle_event(mouse("move", to))
    frame(app, surface)
    assert app.taken(app.active(), app.aim()) == Cell(3, 4)
    app.handle_event(mouse("up", to))
    assert app.drag is None
    board = app.board
    assert game.peg_at(board, Cell(3, 3)) and not game.peg_at(board, Cell(3, 4)) and not game.peg_at(board, Cell(3, 5))
    frame(app, surface)
    assert app.change.moved == (Cell(3, 5), Cell(3, 3)) and app.change.dropped


def test_a_drag_to_a_hole_it_cant_reach_changes_nothing(app):
    app, surface = app
    app.handle_event(mouse("down", center_of(app, 0, 2)))
    app.handle_event(mouse("move", center_of(app, 0, 3)))
    app.handle_event(mouse("up", center_of(app, 3, 3)))
    assert len(app.state.history) == 1


def test_the_keyboard_moves_a_cursor_skips_the_corners_and_jumps(app):
    import pygame

    app, surface = app

    def key(name, mod=0):
        app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=name, mod=mod))

    key(pygame.K_UP)
    assert app.cursor() == CENTER
    key(pygame.K_UP)
    key(pygame.K_UP)
    key(pygame.K_RETURN)
    assert app.state.picked == Cell(3, 1)
    key(pygame.K_DOWN)
    key(pygame.K_DOWN)
    key(pygame.K_RETURN)
    assert len(app.state.history) == 2
    # From row 1, left goes to column 2, and then on past the corner stays put.
    key(pygame.K_UP)
    key(pygame.K_UP)
    for _ in range(3):
        key(pygame.K_LEFT)
    assert app.cursor() == Cell(2, 1)
    key(pygame.K_z, pygame.KMOD_CTRL)
    assert len(app.state.history) == 1
    key(pygame.K_RETURN)
    key(pygame.K_ESCAPE)
    assert app.state.picked is None
