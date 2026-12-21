import os

import pytest

from games.towers import game, saved
from games.towers import state as play
from games.towers.describe import describe_state
from games.towers.drawing import describe_moves, describe_pegs, draw_pegs
from games.towers.model import WATCH_SECONDS, Event, Move


def act(state, *actions):
    """Runs actions such as ("pick", 0), ("drop", 0, 1) or ("let_go",) one after another."""
    for name, *args in actions:
        if name == "let_go":
            state = play.let_go(state)
        elif name == "toggle_pause":
            state = play.toggle_pause(state)
        elif name == "pause":
            state = play.toggle_pause(state, pause_only=True)
        else:
            state = getattr(play, name)(game, state, *args)
    return state


def click_moves(state, moves):
    """Clicks the two pegs of each move."""
    for from_, to in moves:
        state = act(state, ("pick", from_), ("pick", to))
    return state


def watch_to_the_end(state):
    """Runs Watch in frames of 1/20 s until it ends, or for at most a minute."""
    for _ in range(1200):
        if state.watch is None or state.watch.ending is not None:
            break
        state = play.advance_watch(game, state, 0.05)
    return state


def start(size=3, best=None):
    return play.start_game(game, size, best or {})


def test_start_game_stacks_every_disc_on_the_left_peg():
    state = start(4)
    assert describe_pegs(state.pegs) == "[[4, 3, 2, 1], [], []]"
    assert state.moves == 0 and state.lifted is None and state.watch is None


def test_picking_lifts_the_top_disc_and_puts_it_back():
    lifted = act(start(), ("pick", 0))
    assert lifted.lifted == 0
    back = act(lifted, ("pick", 0))
    assert back.lifted is None
    assert back.last == Event("put_back", peg=0)
    assert back.pegs == start().pegs


def test_picking_an_empty_peg_lifts_nothing():
    state = act(start(), ("pick", 1))
    assert state.lifted is None
    assert state.last == Event("empty", peg=1)


def test_the_lifted_disc_moves_to_another_peg_and_counts():
    state = act(start(), ("pick", 0), ("pick", 2))
    assert describe_pegs(state.pegs) == "[[3, 2], [], [1]]"
    assert state.moves == 1 and state.lifted is None


def test_a_clicked_disc_stays_up_when_it_may_not_go_there():
    state = act(start(), ("pick", 0), ("pick", 2), ("pick", 0), ("pick", 2))
    assert draw_pegs(state.pegs) == " 2   |   |\n 3   |   1\n--- --- ---"
    assert state.moves == 1 and state.lifted == 0
    assert state.last == Event("refused", move=Move(0, 2))


def test_a_dragged_disc_falls_back_when_it_may_not_go_there():
    one = act(start(), ("drop", 0, 1))
    assert describe_pegs(one.pegs) == "[[3, 2], [1], []]"
    refused = act(one, ("pick", 0), ("drop", 0, 1))
    assert refused.pegs == one.pegs and refused.lifted is None


def test_let_go_puts_the_disc_back():
    state = act(start(), ("pick", 0), ("let_go",))
    assert state.lifted is None
    fresh = start()
    assert play.let_go(fresh) is fresh


def test_the_game_ends_on_the_right_peg_and_keeps_the_fewest_moves():
    solved = click_moves(start(), game.solve(3, 0, 2))
    assert play.is_over(game, solved)
    assert solved.moves == 7 and solved.is_record and solved.best == {3: 7}
    assert act(solved, ("pick", 2)) is solved


def test_a_longer_game_keeps_the_best():
    detour = [Move(0, 1), Move(1, 0), *game.solve(3, 0, 2)]
    solved = click_moves(start(3, {3: 7, 5: 40}), detour)
    assert play.is_over(game, solved)
    assert solved.moves == 9 and not solved.is_record and solved.best == {3: 7, 5: 40}


def test_restart_and_new_game_keep_the_best():
    solved = click_moves(start(), game.solve(3, 0, 2))
    restarted = act(solved, ("restart",))
    assert restarted.size == 3 and restarted.moves == 0 and restarted.best == {3: 7}
    assert restarted.round == solved.round + 1
    bigger = act(solved, ("new_game", 6))
    assert bigger.size == 6 and len(bigger.pegs[0]) == 6 and bigger.best == {3: 7}


def test_watch_plays_the_solvers_plan_without_touching_the_best():
    played = act(start(4, {4: 20}), ("pick", 0))
    watching = act(played, ("watch",))
    assert watching.lifted is None and watching.moves == 0 and len(watching.watch.plan) == 15
    done = watch_to_the_end(watching)
    assert done.watch.ending == "solved" and done.moves == 15
    assert game.is_solved(done.pegs, 4) and play.is_over(game, done)
    assert done.best == {4: 20} and not done.is_record


def test_watch_moves_seven_discs_in_127_moves():
    done = watch_to_the_end(act(start(7), ("watch",)))
    assert done.watch.ending == "solved" and done.moves == 127
    assert describe_pegs(done.pegs) == "[[], [], [7, 6, 5, 4, 3, 2, 1]]"


def test_watch_lifts_a_disc_and_brings_it_down_a_moment_later():
    watching = play.start_watch(game, start(), [Move(0, 2)])
    period = WATCH_SECONDS[3]
    resting = play.advance_watch(game, watching, period * 0.9)
    assert resting.lifted is None
    up = play.advance_watch(game, resting, period * 0.2)
    assert up.lifted == 0 and up.moves == 0
    down = play.advance_watch(game, up, period * 0.5)
    assert down.lifted is None and describe_pegs(down.pegs) == "[[3, 2], [], [1]]"
    assert down.watch.ending == "unsolved"


def test_watch_stops_at_a_move_that_isnt_allowed():
    done = watch_to_the_end(play.start_watch(game, start(), [Move(0, 1), Move(0, 1)]))
    assert done.watch.ending == "refused" and done.watch.done == 1
    assert describe_pegs(done.pegs) == "[[3, 2], [1], []]"


def test_watch_stops_at_something_that_isnt_a_move():
    done = watch_to_the_end(play.start_watch(game, start(), [Move(0, 2), (0,), "left"]))
    assert done.watch.ending == "refused" and done.watch.done == 1
    assert "isn't a move from one peg to another" in describe_state(game, done)


def test_watch_ends_at_once_when_the_plan_is_empty_or_not_a_list():
    assert play.start_watch(game, start(), []).watch.ending == "unsolved"
    assert play.start_watch(game, start(), None).watch.ending == "unsolved"


def test_watch_pauses_and_takes_no_picks_while_it_plays():
    watching = act(start(), ("watch",))
    paused = act(watching, ("toggle_pause",))
    assert paused.watch.is_paused
    assert play.advance_watch(game, paused, 5) is paused
    assert act(paused, ("pause",)) is paused
    assert not act(paused, ("toggle_pause",)).watch.is_paused
    assert act(watching, ("pick", 0)) is watching


def test_a_pick_after_watch_says_whose_game_it_was():
    done = watch_to_the_end(act(start(), ("watch",)))
    busy = act(done, ("pick", 1))
    assert busy.last == Event("busy")
    assert describe_state(game, busy) == "That was the solver's game. Press Restart to play your own."
    own = act(done, ("restart",))
    assert own.watch is None and describe_pegs(own.pegs) == "[[3, 2, 1], [], []]"


def test_the_line_under_the_board():
    fresh = start()
    assert describe_state(game, fresh).startswith("Move the tower to the right peg")
    assert describe_state(game, act(fresh, ("pick", 0))) == "Disc 1 is up. It can go on the middle or the right peg."
    moved = act(fresh, ("pick", 0), ("pick", 2))
    assert describe_state(game, moved) == "Disc 1 went from the left peg to the right peg."
    refused = act(moved, ("pick", 0), ("pick", 2))
    assert describe_state(game, refused) == "Disc 2 can't go on disc 1: only on a larger disc, or on an empty peg."
    assert describe_state(game, act(moved, ("pick", 1))) == "The middle peg is empty: there's no disc to lift."
    stuck = play.GameState(3, [[3], [1], [2]], None, 0, {})
    assert describe_state(game, act(stuck, ("pick", 0))) == "Disc 3 is up, but it can't go anywhere. Put it back on the left peg."
    solved = click_moves(fresh, game.solve(3, 0, 2))
    assert describe_state(game, solved) == "The whole tower is on the right peg, after 7 moves."
    watching = play.advance_watch(game, act(fresh, ("watch",)), WATCH_SECONDS[3] * 1.5)
    assert describe_state(game, watching) == "Move 1 of 7: disc 1 from the left peg to the right peg."
    assert describe_state(game, act(watching, ("toggle_pause",))) == "Paused after move 1 of 7. Press Resume, or P, to go on."


def test_moves_and_pegs_as_text():
    assert describe_moves([Move(0, 2), (2, 1)]) == "Move(from_=0, to=2)\nMove(from_=2, to=1)\n(2 moves)"
    assert describe_moves([]) == "an empty list"
    assert describe_pegs(([3], (2, 1), [])) == "[[3], [2, 1], []]"
    assert describe_pegs(None) == "None"


def test_odd_pegs_from_a_learner_become_three_lists_of_numbers():
    assert play.three_pegs([[3, 2, 1]]) == [[3, 2, 1], [], []]
    assert play.three_pegs(None) == [[], [], []]
    assert play.three_pegs([[2, "x", 1], 5, [], [9]]) == [[2, 1], [], []]


def test_saved_values_load_only_whole_numbers_above_0_and_sizes_there_are(tmp_path, monkeypatch):
    from games.shared import storage

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    assert saved.load_best() == {} and saved.load_size() == 4
    storage.save(saved.BEST_KEY, {"3": 7, "4": "many", "5": 2.5, "6": -1, "7": True})
    assert saved.load_best() == {3: 7}
    saved.save_best({7: 130})
    assert saved.load_best() == {7: 130}
    saved.save_size(6)
    assert saved.load_size() == 6
    for wrong in [12, "5", True, None]:
        storage.save(saved.SIZE_KEY, wrong)
        assert saved.load_size() == 4
    storage.save(saved.BEST_KEY, [1, 2])
    assert saved.load_best() == {}


# The app, played through its events.


@pytest.fixture
def app(tmp_path, monkeypatch):
    os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
    import pygame

    from games.shared import storage
    from games.towers.app import App

    monkeypatch.setattr(storage, "PATH", tmp_path / "python.json")
    pygame.init()
    surface = pygame.Surface((1040, 760))
    app = App(game)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))
    return app, surface


def frame(app, surface, seconds=1 / 60):
    import pygame

    app.update(seconds)
    app.draw(surface, pygame.Rect(24, 56, 992, 692))


def mouse(kind, pos):
    import pygame

    if kind == "move":
        return pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(1, 0, 0))
    types = {"down": pygame.MOUSEBUTTONDOWN, "up": pygame.MOUSEBUTTONUP}
    return pygame.event.Event(types[kind], pos=pos, button=1)


def key(app, name):
    import pygame

    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=name, mod=0))


def peg_point(app, peg):
    rect = app.board_rect
    return (int(rect.x + (peg * 2 + 1) / 6 * rect.width), rect.centery)


def click(app, surface, peg):
    pos = peg_point(app, peg)
    for kind in ["move", "down", "up"]:
        app.handle_event(mouse(kind, pos))
    frame(app, surface)


def press_button(app, surface, button):
    app.handle_event(mouse("down", button.rect.center))
    frame(app, surface)


def test_the_app_plays_a_whole_game_with_clicks_and_remembers_the_best(app):
    app, surface = app
    press_button(app, surface, app.size_buttons[0])
    assert app.state.size == 3 and saved.load_size() == 3
    for from_, to in game.solve(3, 0, 2):
        click(app, surface, from_)
        assert app.state.lifted == from_
        click(app, surface, to)
    assert app.is_over() and app.state.moves == 7
    assert saved.load_best() == {3: 7}
    for _ in range(40):
        frame(app, surface)
    assert app.result_shown() and app.result_button.label == "Play again"
    press_button(app, surface, app.result_button)
    assert app.state.moves == 0 and app.state.best == {3: 7}


def test_keys_lift_and_drop_discs_and_escape_puts_one_back(app):
    import pygame

    app, surface = app
    key(app, pygame.K_1)
    assert app.state.lifted == 0
    key(app, pygame.K_ESCAPE)
    assert app.state.lifted is None
    key(app, pygame.K_1)
    key(app, pygame.K_3)
    assert describe_pegs(app.state.pegs) == "[[4, 3, 2], [], [1]]"
    frame(app, surface)


def test_a_disc_can_be_dragged_to_another_peg(app):
    app, surface = app
    start, to = peg_point(app, 0), peg_point(app, 1)
    app.handle_event(mouse("down", start))
    app.handle_event(mouse("move", (start[0] + 3, start[1])))
    assert app.drag is None
    app.handle_event(mouse("move", (start[0] + 40, start[1] - 30)))
    assert app.drag is not None and app.state.lifted == 0
    app.handle_event(mouse("move", to))
    assert app.drag.over == 1
    frame(app, surface)
    app.handle_event(mouse("up", to))
    assert app.drag is None
    assert describe_pegs(app.state.pegs) == "[[4, 3, 2], [1], []]"
    frame(app, surface)
    # A drag onto a smaller disc falls back.
    app.handle_event(mouse("down", start))
    app.handle_event(mouse("move", to))
    app.handle_event(mouse("up", to))
    assert describe_pegs(app.state.pegs) == "[[4, 3, 2], [1], []]" and app.state.lifted is None


def test_watch_plays_seven_discs_to_the_end_with_pause_and_stop(app):
    import pygame

    app, surface = app
    press_button(app, surface, app.size_buttons[4])
    press_button(app, surface, app.watch_button)
    assert app.is_watching()
    for _ in range(60):
        frame(app, surface, 0.1)
    key(app, pygame.K_p)
    assert app.state.watch.is_paused
    done = app.state.watch.done
    for _ in range(20):
        frame(app, surface, 0.1)
    assert app.state.watch.done == done and app.pause_button.label == "Resume"
    key(app, pygame.K_SPACE)
    assert not app.state.watch.is_paused
    for _ in range(400):
        frame(app, surface, 0.1)
    assert app.state.watch.ending == "solved" and app.state.moves == 127
    assert app.result_shown() and app.result_button.label == "Your turn"
    assert app.state.best == {}
    press_button(app, surface, app.result_button)
    assert app.state.watch is None and len(app.state.pegs[0]) == 7
    press_button(app, surface, app.watch_button)
    press_button(app, surface, app.stop_button)
    assert app.state.watch is None


def test_leaving_the_window_pauses_watch(app):
    import pygame

    app, surface = app
    press_button(app, surface, app.watch_button)
    app.handle_event(pygame.event.Event(pygame.WINDOWFOCUSLOST))
    assert app.state.watch.is_paused


def test_the_app_runs_on_the_starters(app):
    import pygame

    import learn.towers as starters
    from games.towers.app import App

    _, surface = app
    starter_app = App(starters)
    for peg in [0, 1, 0, 2]:
        frame(starter_app, surface)
        click(starter_app, surface, peg)
    key(starter_app, pygame.K_1)
    press_button(starter_app, surface, starter_app.watch_button)
    for _ in range(50):
        frame(starter_app, surface, 0.1)
    assert starter_app.state.watch.ending == "unsolved"
