import pygame
import pytest

from games.dotsandboxes import game, saved
from games.dotsandboxes import state as play
from games.dotsandboxes.app import App
from games.dotsandboxes.describe import box_count, dot_name, line_name
from games.dotsandboxes.drawing import draw, game_from
from games.dotsandboxes.geometry import ends_of, line_after_key, on_board
from games.dotsandboxes.model import Box, Line, Move, Point
from games.shared import storage


def across(col, row):
    return Line("across", col, row)


def down(col, row):
    return Line("down", col, row)


def two_players(size=3):
    return play.start_match(2, "medium", size)


def draw_all(match, *lines):
    for line in lines:
        match = play.draw(game, match, line)
    return match


def test_lines_are_drawn_and_the_turn_passes_when_no_box_is_taken():
    match = draw_all(two_players(), across(0, 0), down(0, 0))
    assert match.game.lines == [across(0, 0), down(0, 0)]
    assert match.game.turn == "blue"
    assert [move.player for move in match.moves] == ["blue", "red"]


def test_lines_that_are_drawn_or_off_the_board_are_ignored():
    match = draw_all(two_players(), across(0, 0))
    for line in [across(0, 0), across(3, 0), down(0, 3), down(-1, 0), Line("sideways", 0, 0), None, ("across", 1, 0)]:
        assert play.draw(game, match, line) is match


def test_completed_boxes_go_to_the_player_who_then_draws_again():
    match = draw_all(two_players(), across(0, 0), down(0, 0), across(0, 1), down(1, 0))
    assert match.game.owners[0][0] == "red"
    assert match.game.turn == "red"
    assert match.moves[-1] == Move(down(1, 0), "red", 1)


def test_play_stops_when_every_line_is_drawn():
    match = draw_all(two_players(), *game.all_lines(3))
    assert game.is_over(match.game)
    assert len(match.moves) == 24
    assert sum(game.scores(match.game.owners)) == 9
    assert play.draw(game, match, across(0, 0)) is match


def test_new_games_and_every_option_start_afresh():
    played = draw_all(two_players(), across(0, 0))
    for after in [play.new_match(played), play.choose_players(played, 1), play.choose_level(played, "easy"), play.choose_size(played, 5)]:
        assert after.game.lines == []
        assert after.moves == ()
        assert after.game.turn == "blue"
    bigger = play.choose_size(played, 5)
    assert bigger.size == 5
    assert bigger.game == play.new_game(5)
    assert play.choose_players(played, 1).players == 1
    assert play.choose_level(played, "easy").level == "easy"


def test_a_draw_line_that_returns_no_game_gives_a_clear_error():
    class Broken:
        is_over = staticmethod(game.is_over)
        is_drawn = staticmethod(game.is_drawn)
        draw_line = staticmethod(lambda state, line: None)

    with pytest.raises(TypeError, match="draw_line returned None"):
        play.draw(Broken, two_players(), across(0, 0))


def test_scores_that_are_not_scores_give_a_clear_error():
    class Broken:
        scores = staticmethod(lambda owners: {"blue": 0, "red": 0})

    with pytest.raises(TypeError, match="scores returned"):
        play.score_of(Broken, [[None]])


def always(value):
    return lambda: value


OFFER = game_from(
    """
    ·───·   ·
    │   │
    ·   ·   ·

    ·   ·   ·""",
    "red",
)


def test_easy_draws_any_free_line():
    free = [line for line in game.all_lines(2) if not game.is_drawn(OFFER.lines, line)]
    assert play.computer_line(game, OFFER, "easy", always(0)) == free[0]
    assert play.computer_line(game, OFFER, "easy", always(0.99)) == free[-1]


def test_medium_takes_a_box():
    assert play.computer_line(game, OFFER, "medium", always(0.5)) == across(0, 1)


def test_no_line_once_every_line_is_drawn():
    full = play.new_game(3)
    full = play.GameState(3, game.all_lines(3), full.owners, "red")
    assert play.computer_line(game, full, "easy") is None
    assert play.computer_line(game, full, "medium") is None


def test_whole_games_on_both_levels_and_medium_only_gives_boxes_away_when_it_must():
    for level in ("easy", "medium"):
        for _ in range(20):
            match = play.start_match(1, level, 4)
            while not game.is_over(match.game):
                state = match.game
                line = play.computer_line(game, state, level)
                assert line is not None
                if level == "medium":
                    takes = len(game.completed_by(state.lines, line, state.size)) > 0
                    safe = game.safe_lines(state.lines, state.size)
                    assert takes or not safe or line in safe
                match = play.draw(game, match, line)
            assert sum(game.scores(match.game.owners)) == 16
            assert len(match.moves) == 40


def test_count_taken_and_last_turn():
    before = play.new_game(2).owners
    assert play.count_taken(before, [["blue", None], [None, "blue"]]) == 2
    assert play.count_taken(before, before) == 0
    assert play.count_taken(before, [["blue"]]) == 1
    moves = [Move(across(0, 0), "blue", 0), Move(across(1, 0), "red", 0), Move(across(0, 1), "red", 1)]
    assert play.last_turn(()) == []
    assert play.last_turn(tuple(moves)) == moves[1:]


def test_winner_or_a_draw():
    won = game_from("·───·───·\n│ B │ R │\n·───·───·\n│ B │ B │\n·───·───·")
    assert play.winner_of(game, won) == "blue"
    drawn = game_from("·───·───·\n│ B │ R │\n·───·───·\n│ R │ B │\n·───·───·")
    assert play.winner_of(game, drawn) is None


def test_lines_on_the_board():
    assert all(on_board(line, 3) for line in game.all_lines(3))
    assert on_board(across(2, 3), 3)
    assert not on_board(across(3, 0), 3)
    assert on_board(down(3, 2), 3)
    assert not on_board(down(0, 3), 3)
    assert not on_board(Line("across", 0.5, 0), 3)
    assert not on_board(Line("across", True, 0), 3)


def test_the_keyboard_cursor_moves_between_lines():
    assert line_after_key(across(0, 0), "right", 3) == across(1, 0)
    assert line_after_key(across(2, 0), "right", 3) == across(2, 0)
    assert line_after_key(across(0, 0), "left", 3) == across(0, 0)
    assert line_after_key(across(1, 0), "up", 3) == across(1, 0)
    assert line_after_key(across(1, 0), "down", 3) == down(1, 0)
    assert line_after_key(down(1, 0), "down", 3) == across(1, 1)
    assert line_after_key(down(1, 0), "up", 3) == across(1, 0)
    assert line_after_key(down(3, 2), "down", 3) == across(2, 3)
    assert line_after_key(across(2, 3), "down", 3) == across(2, 3)
    assert line_after_key(down(3, 1), "right", 3) == down(3, 1)


def test_the_arrow_keys_reach_every_line():
    seen = set()
    todo = [across(0, 0)]
    while todo:
        line = todo.pop()
        if line in seen:
            continue
        seen.add(line)
        todo += [line_after_key(line, key, 4) for key in ("left", "right", "up", "down")]
    assert len(seen) == len(game.all_lines(4))


def test_names_of_dots_lines_and_counts():
    assert dot_name(Point(0, 0)) == "A1"
    assert line_name(across(1, 0)) == "B1 to C1"
    assert line_name(down(3, 2)) == "D3 to D4"
    assert ends_of(down(3, 2)) == (Point(3, 2), Point(3, 3))
    assert box_count(1) == "1 box"
    assert box_count(3) == "3 boxes"


def test_game_from_reads_back_what_draw_draws():
    drawing = "\n".join(["·───·───·───·", "│ B │       │", "·───·   ·───·", "        │ R", "·   ·   ·   ·", "", "·───·───·   ·"])
    state = game_from(drawing, "red")
    assert state.size == 3
    assert state.owners[0][0] == "blue"
    assert state.owners[1][2] == "red"
    assert len(state.lines) == 11
    assert draw(state) == drawing
    marked = drawing.replace("│ B │       │", "│ B ║       │").replace("\n\n", "\n          ?\n")
    assert draw(state, down(1, 0), Box(2, 2)) == marked


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_starts_with_one_player_on_medium_four_by_four(store):
    assert saved.load_options() == (1, "medium", 4)


def test_saved_keeps_what_makes_sense_and_drops_the_rest(store):
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "hard", "size": 9})
    assert saved.load_options() == (2, "medium", 4)
    storage.save(saved.OPTIONS_KEY, {"players": 1, "level": "easy", "size": True})
    assert saved.load_options() == (1, "easy", 4)


def test_saved_reads_back_what_it_saved(store):
    saved.save_options(2, "easy", 5)
    assert saved.load_options() == (2, "easy", 5)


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


def move(app, pos):
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(0, 0, 0)))


def click(app, pos):
    move(app, pos)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))


def press(app, key):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode="", scancode=0))


def test_two_players_play_a_whole_game_with_the_mouse(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    click(app, app.size_buttons[0].rect.center)
    frame(app, screen)
    assert (app.match.players, app.match.size) == (2, 3)
    assert saved.load_options() == (2, "medium", 3)
    assert app.readout() == "Blue begins: draw a line between two dots."

    for line in [across(0, 0), down(0, 0), across(0, 1)]:
        click(app, app.line_center(line))
        frame(app, screen)
    assert app.readout() == "Red’s turn."
    move(app, app.line_center(down(1, 0)))
    frame(app, screen)
    assert app.preview() == down(1, 0)
    click(app, app.line_center(down(1, 0)))
    frame(app, screen)
    assert app.match.game.owners[0][0] == "red"
    assert app.readout() == "Red took 1 box and goes again."
    click(app, app.line_center(down(1, 0)))
    frame(app, screen)
    assert len(app.match.game.lines) == 4, "a drawn line can't be drawn again"

    for line in game.all_lines(3):
        if not game.is_drawn(app.match.game.lines, line):
            click(app, app.line_center(line))
            frame(app, screen)
    assert game.is_over(app.match.game)
    blue, red = game.scores(app.match.game.owners)
    assert blue + red == 9
    assert app.readout().endswith(f" {blue} to {red}.")
    for _ in range(40):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.match.game.lines == []


def test_the_keyboard_moves_the_cursor_and_draws(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.cursor == across(0, 0)
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_DOWN)
    assert app.cursor == down(1, 0)
    assert app.readout().startswith("B1 to B2: free. ")
    press(app, pygame.K_RETURN)
    frame(app, screen)
    assert app.match.game.lines == [down(1, 0)]
    assert app.readout().startswith("B1 to B2: drawn. ")
    click(app, (5, 5))
    assert app.cursor is None


def test_the_computer_answers_after_a_moment_and_plays_to_the_end(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.size_buttons[0].rect.center)
    click(app, app.level_buttons[0].rect.center)
    frame(app, screen)
    assert app.match.level == "easy"
    while not game.is_over(app.match.game):
        if app.match.game.turn == "blue":
            line = next(line for line in game.all_lines(3) if not game.is_drawn(app.match.game.lines, line))
            click(app, app.line_center(line))
        frame(app, screen, 0.1)
    assert sum(game.scores(app.match.game.owners)) == 9
    assert all(move.player in ("blue", "red") for move in app.match.moves)
    assert "red" in {move.player for move in app.match.moves}


def test_level_buttons_do_nothing_with_two_players(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    assert app.match.level == "medium"


def test_a_computer_that_finds_no_line_says_so(screen):
    app = App(starter_rules())
    frame(app, screen)
    press(app, pygame.K_RETURN)
    press(app, pygame.K_RETURN)
    frame(app, screen)
    assert app.match.game.lines == [across(0, 0)]
    for _ in range(40):
        frame(app, screen)
    assert app.describe_turn() == "The computer can’t find a line to draw."


def starter_rules():
    """The finished functions, except all_lines and the computer's, as a learner has them at first."""

    class Rules:
        pass

    for name in ("nearest_line", "is_drawn", "sides_drawn", "boxes_of", "completed_by", "draw_line", "scores", "is_over", "safe_lines"):
        setattr(Rules, name, staticmethod(getattr(game, name)))
    Rules.all_lines = staticmethod(lambda size: [])
    Rules.is_over = staticmethod(lambda state: False)
    Rules.choose_line = staticmethod(lambda state, random=None: None)
    return Rules
