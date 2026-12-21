from dataclasses import replace

import pygame
import pytest

from games.blocks import game
from games.blocks import state as play
from games.blocks.drawing import draw_well, well_from
from games.blocks.model import BLOCKS, CLEAR_SECONDS, LOCK_SECONDS, SHAPES, Cell, Clear, Piece
from games.shared import storage


def playing(**changes):
    return replace(play.start_game(game, 0, lambda: 0), **{"status": "playing", **changes})


def wait(state, seconds):
    """Advances in steps of a tenth of a second, seconds long."""
    time = 0.0
    while time < seconds - 1e-9:
        state = play.advance(game, state, 0.1, lambda: 0)
        time += 0.1
    return state


def piece(shape, col, row):
    return replace(play.spawn(shape), col=col, row=row)


def cols_of(state):
    """The columns of the falling piece."""
    return [cell.col for cell in game.cells_of(state.piece)]


def upright_i(col, row):
    """An I piece standing up in the third column of its box."""
    return replace(piece("I", col, row), blocks=tuple(Cell(2, each) for each in range(4)))


#: Bottom rows with a gap at column 0, where an upright I piece fits.
GAP_AT_LEFT = well_from("\n".join([". Z Z Z Z Z Z Z Z Z"] * 4))


def test_start_game_waits_for_the_first_key_with_a_piece_at_the_top_and_the_next_known():
    state = play.start_game(game, 7, lambda: 0)
    assert state.status == "ready"
    assert state.best == 7
    assert state.well == play.empty_well()
    assert state.piece == play.spawn("I")
    assert state.next == "O"
    assert list(state.bag) == ["T", "S", "Z", "J", "L"]


def test_every_shape_comes_in_in_the_middle_of_the_top_row():
    for shape in SHAPES:
        cells = game.cells_of(play.spawn(shape))
        cols = [cell.col for cell in cells]
        assert 8 <= min(cols) + max(cols) <= 10
        assert min(cell.row for cell in cells) <= 1


def test_advance_does_nothing_unless_the_game_is_being_played():
    for status in ["ready", "paused", "over"]:
        state = playing(status=status)
        assert play.advance(game, state, 1) is state


def test_the_piece_falls_one_row_a_second_at_level_1():
    start = playing()
    waiting = play.advance(game, start, 0.6)
    assert waiting.piece is start.piece
    fallen = play.advance(game, waiting, 0.5)
    assert fallen.piece.row == 1
    assert fallen.wait == pytest.approx(0.1)


def test_the_piece_falls_at_most_one_row_at_a_time_however_long_the_wait():
    assert play.advance(game, playing(), 10).piece.row == 1


def test_pieces_fall_faster_at_higher_levels():
    assert [play.level_for(0), play.level_for(9), play.level_for(10)] == [1, 1, 2]
    assert play.fall_seconds(game, playing(lines=20)) == pytest.approx(0.5)


def test_a_piece_that_lies_on_something_locks_a_moment_later():
    start = playing(piece=piece("O", 4, 18))
    lying = wait(start, 0.9)
    assert lying.piece == start.piece
    locked = wait(lying, 0.2)
    assert draw_well(locked.well) == draw_well(well_from("""
        . . . . O O . . . .
        . . . . O O . . . .
    """))
    # The next piece comes in, and another shape is lined up.
    assert locked.piece == play.spawn(start.next)
    assert locked.next == start.bag[0]
    assert list(locked.bag) == list(start.bag[1:])


def test_locking_waits_lock_seconds_even_when_pieces_fall_fast():
    start = playing(piece=piece("O", 4, 18), lines=150)
    assert wait(start, LOCK_SECONDS - 0.1).piece is start.piece
    assert wait(start, LOCK_SECONDS + 0.1).piece is not start.piece


def test_full_rows_flash_then_go_and_the_next_piece_comes():
    start = playing(well=GAP_AT_LEFT, piece=piece("I", -2, 15))
    upright = play.turn(game, start)
    assert cols_of(upright) == [0, 0, 0, 0]
    dropped = play.hard_drop(game, upright, lambda: 0)
    assert dropped.piece is None
    assert list(dropped.clearing) == [16, 17, 18, 19]
    assert (dropped.lines, dropped.score) == (4, 1600)
    assert dropped.last_clear == Clear(4, 1600, None)

    flashing = play.advance(game, dropped, CLEAR_SECONDS - 0.05)
    assert flashing.piece is None
    cleared = play.advance(game, flashing, 0.1, lambda: 0)
    assert cleared.well == play.empty_well()
    assert list(cleared.clearing) == []
    assert cleared.piece == play.spawn(start.next)


def test_clears_score_more_at_higher_levels_and_say_when_the_level_goes_up():
    start = playing(well=well_from(". Z Z Z Z Z Z Z Z Z"), piece=piece("I", -2, 0), lines=19)
    dropped = play.hard_drop(game, play.turn(game, start), lambda: 0)
    assert (dropped.score, dropped.lines) == (200, 20)
    assert dropped.last_clear == Clear(1, 200, 3)


def test_only_full_rows_that_the_piece_landed_in_count():
    # A full row that is already there, from code still being written in learn/
    start = playing(well=well_from("Z Z Z Z Z Z Z Z Z Z"), piece=piece("O", 0, 0))
    dropped = play.hard_drop(game, start, lambda: 0)
    assert list(dropped.clearing) == []
    assert dropped.lines == 0
    assert dropped.piece == play.spawn(start.next)


def test_the_game_ends_when_a_new_piece_does_not_fit_and_keeps_the_best_score():
    # A tower in the middle, right up to the second row
    tower = well_from("\n".join([". . . J J J J . . ."] * 19))

    def end(score):
        return play.hard_drop(game, playing(well=tower, piece=piece("O", 0, 0), score=score, best=50), lambda: 0)

    over = end(10)
    assert over.status == "over"
    assert (over.best, over.is_record) == (50, False)
    assert (end(90).best, end(90).is_record) == (90, True)


def test_the_first_move_starts_a_game_that_waits():
    moved = play.move(game, play.start_game(game, 0, lambda: 0), -1)
    assert moved.status == "playing"
    assert moved.piece.col == 2


def test_pieces_move_sideways_but_not_through_a_wall():
    state = playing()
    for _ in range(10):
        state = play.move(game, state, 1)
    assert max(cell.col for cell in game.cells_of(state.piece)) == 9


def test_a_turn_pushes_the_piece_off_a_wall_to_make_room():
    upright = playing(piece=upright_i(-2, 5))
    assert cols_of(upright) == [0, 0, 0, 0]
    assert sorted(cols_of(play.turn(game, upright))) == [0, 1, 2, 3]


def test_a_piece_that_cannot_turn_stays_as_it_is():
    shaft = playing(well=well_from("\n".join(["J J J J . J J J J J"] * 6)), piece=upright_i(2, 15))
    assert play.turn(game, shaft) is shaft


def test_a_soft_drop_goes_down_a_row_or_locks_a_piece_that_lies_on_something():
    down = play.soft_drop(game, playing(wait=0.7), lambda: 0)
    assert down.piece.row == 1
    assert down.wait == 0
    lying = playing(piece=piece("O", 0, 18))
    locked = play.soft_drop(game, lying, lambda: 0)
    assert locked.well[19][0] == "O"
    assert locked.piece == play.spawn(lying.next)


def test_a_hard_drop_goes_all_the_way_and_locks():
    state = play.hard_drop(game, playing(piece=piece("T", 0, 0)), lambda: 0)
    assert draw_well(state.well) == draw_well(well_from("""
        . T . . . . . . . .
        T T T . . . . . . .
    """))


def test_pause_ignore_moves_while_paused_and_go_on():
    paused = play.toggle_pause(playing())
    assert paused.status == "paused"
    assert play.move(game, paused, 1) is paused
    assert play.pause(paused) is paused
    assert play.toggle_pause(paused).status == "playing"
    over = playing(status="over")
    assert play.toggle_pause(over) is over
    assert play.hard_drop(game, over, lambda: 0) is over


def test_a_new_game_keeps_the_best_score():
    over = playing(status="over", score=400, best=900, lines=4)
    numbers = iter([0.99, 0])
    following = play.new_game(game, over, lambda: next(numbers))
    assert following.status == "ready"
    assert (following.score, following.lines, following.best) == (0, 0, 900)
    assert following.piece.shape == "L"
    assert following.next == "I"


def test_a_speed_of_zero_stops_the_piece_instead_of_crashing():
    class Stuck:
        def __getattr__(self, name):
            return getattr(game, name)

        @staticmethod
        def speed_for(level):
            return 0

    state = playing()
    assert play.advance(Stuck(), state, 5).piece is state.piece


def test_the_starters_run_without_crashing():
    import learn.blocks as starters

    state = play.start_game(starters, 0, lambda: 0.5)
    for action in [lambda s: play.move(starters, s, -1), lambda s: play.turn(starters, s), lambda s: play.soft_drop(starters, s, lambda: 0.5)]:
        state = action(state)
    for _ in range(100):
        state = play.advance(starters, state, 0.1, lambda: 0.5)
        state = play.hard_drop(starters, state, lambda: 0.5)
    assert state.status == "playing"


def test_the_window_plays_with_the_keyboard_and_the_mouse(tmp_path, monkeypatch):
    from games.blocks.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    # The buttons ask where the mouse is, which needs the video system, but no window.
    monkeypatch.setenv("SDL_VIDEODRIVER", "dummy")
    pygame.display.init()
    pygame.font.init()
    surface = pygame.Surface((1040, 760))
    area = pygame.Rect(24, 56, 992, 692)
    app = App(game)
    app.draw(surface, area)

    def press(key, scancode=0, up=True):
        app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, scancode=scancode))
        if up:
            app.handle_event(pygame.event.Event(pygame.KEYUP, key=key, mod=0, scancode=scancode))

    def click(pos):
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))
        app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=pos, button=1))

    # A click on the well starts the game.
    click(app.frame_rect.center)
    assert app.state.status == "playing"
    # Left moves; held down, it repeats.
    col = app.state.piece.col
    press(pygame.K_LEFT, up=False)
    press(pygame.K_LEFT, up=False)
    press(pygame.K_LEFT)
    assert app.state.piece.col == col - 3
    # Up turns, but not again while held down.
    blocks = app.state.piece.blocks
    press(pygame.K_UP, up=False)
    turned = app.state.piece.blocks
    assert turned != blocks
    press(pygame.K_UP)
    assert app.state.piece.blocks == turned
    # Leaving the window pauses; P goes on.
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    assert app.state.status == "paused"
    press(pygame.K_p)
    assert app.state.status == "playing"
    # Space drops, and the next piece comes in.
    shape = app.state.next
    press(pygame.K_SPACE)
    assert app.state.piece.shape == shape
    # The pad: a held Right repeats.
    app.draw(surface, area)
    col = app.state.piece.col
    right = app.pad_rects["right"].center
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=right, button=1))
    assert app.state.piece.col == col + 1
    app.update(0.3)
    assert app.state.piece.col >= col + 2
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONUP, pos=right, button=1))
    assert app.pad_pressed is None
    # Drop pieces until the well is full.
    for _ in range(300):
        if app.state.status == "over":
            break
        press(pygame.K_SPACE)
        app.update(0.1)
        app.draw(surface, area)
    assert app.state.status == "over"
    for _ in range(10):
        app.update(0.1)
        app.draw(surface, area)
    assert app.showing_result()
    press(pygame.K_RETURN)
    assert app.state.status == "ready"
