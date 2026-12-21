import pygame
import pytest

from games.mancala import game, layout, saved
from games.mancala import state as play
from games.mancala.app import App
from games.mancala.describe import pit_number, stone_count
from games.mancala.drawing import PIT_NUMBERS, board_from, draw_board
from games.mancala.model import GameState, Move
from games.shared import storage


def total(board):
    return sum(board)


def match_on(board, turn="green"):
    """A match on board, with turn to play and nothing being shown."""
    match = play.start_match(2, "easy")
    return play.replace(match, game=GameState(board, turn))


def seeded(seed):
    """The same numbers every time, from a seed."""
    state = seed

    def random():
        nonlocal state
        state = (state * 1103515245 + 12345) % 2147483648
        return state / 2147483648

    return random


def test_start_board_has_4_stones_in_every_pit_and_empty_stores():
    assert draw_board(play.start_board()) == draw_board(board_from("4 4 4 4 4 4\n0 0\n4 4 4 4 4 4"))
    assert total(play.start_board()) == 48
    assert play.new_game().turn == "green"


def test_sowing_into_the_store_gives_another_turn():
    match = play.sow_pit(game, match_on(play.start_board()), 2, animate=False)
    assert draw_board(match.game.board) == draw_board(board_from("4 4 4 4 4 4\n0 1\n4 4 0 5 5 5"))
    assert match.game.turn == "green"
    assert match.last_move == Move("green", 2, 4, 6, True, 0, 0)
    assert match.frames == ()


def test_otherwise_the_turn_passes():
    match = play.sow_pit(game, match_on(play.start_board()), 0, animate=False)
    assert match.game.turn == "purple"
    assert match.last_move.last == 4


def test_the_stones_are_picked_up_then_dropped_one_at_a_time():
    match = play.sow_pit(game, match_on(play.start_board()), 3)
    assert [frame.kind for frame in match.frames] == ["pick", "drop", "drop", "drop", "drop"]
    assert [frame.hand for frame in match.frames] == [3, 4, 5, 6, 7]
    assert [frame.holding for frame in match.frames] == [4, 3, 2, 1, 0]
    assert match.frames[0].board[3] == 0
    assert match.frames[-1].board == match.game.board
    assert match.frame == 0


def test_a_move_waits_until_the_one_before_it_has_been_shown():
    match = play.sow_pit(game, match_on(play.start_board()), 2)
    assert play.sow_pit(game, match, 3) is match
    for _ in match.frames:
        match = play.tick(match)
    assert match.frame == len(match.frames)
    assert play.tick(match) is match
    after = play.sow_pit(game, match, 3)
    assert after is not match
    assert after.frame == 0


def test_empty_pits_the_other_players_pits_and_stores_do_nothing():
    match = match_on(board_from("4 4 4 4 4 4\n0 1\n4 4 0 5 5 5"))
    for pit in [2, 6, 7, 12, 13, -1, 14, None, "3"]:
        assert play.sow_pit(game, match, pit, animate=False) is match


def test_a_capture_takes_the_stones_across_and_is_shown():
    no_capture = play.sow_pit(game, match_on(board_from("3 1 5 2 4 4\n0 0\n2 0 4 4 4 3")), 0)
    # 2 stones go to pits 1 and 2: pit 2 had 4, so no capture.
    assert no_capture.last_move.captured == 0
    after = play.sow_pit(game, match_on(board_from("3 1 5 2 4 4\n0 0\n1 0 4 4 4 3")), 0)
    assert draw_board(after.game.board) == draw_board(board_from("3 0 5 2 4 4\n0 2\n0 0 4 4 4 3"))
    assert after.last_move.captured == 2
    assert after.game.turn == "purple"
    assert after.frames[-1].kind == "capture"
    assert after.frames[-1].taken == (1, 11)


def test_the_game_ends_when_a_side_is_empty_and_the_rest_is_swept():
    match = play.sow_pit(game, match_on(board_from("1 0 2 0 3 0\n20 21\n0 0 0 0 0 1")), 5)
    assert draw_board(match.game.board) == draw_board(board_from("0 0 0 0 0 0\n26 22\n0 0 0 0 0 0"))
    assert game.is_over(match.game.board)
    assert not match.last_move.again
    assert match.last_move.swept == 6
    assert match.frames[-1].kind == "sweep"
    assert game.winner(match.game.board) == "purple"


def test_new_options_start_again():
    played = play.sow_pit(game, match_on(play.start_board()), 0, animate=False)
    fresh = play.choose_level(play.choose_players(played, 1), "medium")
    assert (fresh.players, fresh.level, fresh.last_move) == (1, "medium", None)
    assert fresh.game == play.new_game()
    assert play.new_match(played).game == play.new_game()


def test_frames_are_quicker_when_there_are_many_stones():
    drop = play.Frame("drop", [], 0, 0, ())
    assert play.frame_duration(drop, 4) == 0.26
    assert play.frame_duration(drop, 20) == 0.13
    assert play.frame_duration(drop, 48) == 0.09
    assert play.frame_duration(drop, 16) == 0.163


COMPUTER_BOARD = board_from("0 5 3 0 0 2\n9 11\n3 2 4 6 1 2")


def test_easy_picks_any_pit_with_stones():
    picks = {play.computer_move(game, COMPUTER_BOARD, "purple", "easy", lambda random=random: random) for random in [0, 0.2, 0.4, 0.6, 0.8, 0.99]}
    assert sorted(picks) == [7, 10, 11]


def test_medium_goes_for_another_turn():
    for random in [0, 0.5, 0.99]:
        assert play.computer_move(game, COMPUTER_BOARD, "purple", "medium", lambda: random) == 10


def test_no_move_on_a_side_without_stones():
    empty = board_from("0 0 0 0 0 0\n20 20\n1 1 1 1 1 3")
    assert play.computer_move(game, empty, "purple", "easy") is None
    assert play.computer_move(game, empty, "purple", "medium") is None


@pytest.mark.parametrize("seed", [1, 2, 3, 4, 5])
def test_a_whole_game_ends_with_every_stone_in_a_store(seed):
    random = seeded(seed)
    current = play.new_game()
    moves = 0
    while not game.is_over(current.board) and moves < 500:
        level = "easy" if current.turn == "green" else "medium"
        pit = play.computer_move(game, current.board, current.turn, level, random)
        assert pit is not None
        current, _, frames = play.play_move(game, current, pit)
        assert total(current.board) == 48
        assert frames[-1].board == current.board
        moves += 1
    assert game.is_over(current.board)
    assert current.board[6] + current.board[13] == 48


def test_steps_that_return_no_board_give_a_clear_error():
    class Broken:
        pass

    for name in ("pits_of", "store_of", "next_pit", "is_extra_turn", "opposite_pit", "capture", "is_over", "sweep", "winner", "choose_move"):
        setattr(Broken, name, staticmethod(getattr(game, name)))
    Broken.sow = staticmethod(lambda board, pit, player: None)
    with pytest.raises(TypeError, match="sow returned None instead of Sowing"):
        play.sow_pit(Broken, match_on(play.start_board()), 2)
    Broken.sow = staticmethod(game.sow)
    Broken.capture = staticmethod(lambda board, last, player: board[:13])
    with pytest.raises(TypeError, match="capture returned .* instead of a board of 14 numbers"):
        play.sow_pit(Broken, match_on(play.start_board()), 2)


def test_board_from_and_draw_board_read_each_other():
    board = board_from(PIT_NUMBERS)
    assert board == list(range(14))
    assert draw_board([1, 2]).endswith("(2 numbers instead of 14)")
    assert draw_board(None) == "None"
    assert "[ 4]" in draw_board(play.start_board(), 2)


def test_layout_finds_the_pit_under_a_point():
    for index in range(14):
        x, y = layout.center_of(index)
        assert layout.pit_at(x, y) == (None if layout.is_store(index) else index)
    assert layout.pit_at(50, 82) is None
    assert layout.pit_at(150, 300) is None
    assert len(layout.stones_of(48, 6)) == 48


def test_words():
    assert [pit_number(pit) for pit in (0, 5, 7, 12)] == [1, 6, 1, 6]
    assert stone_count(1) == "1 stone"
    assert stone_count(4) == "4 stones"


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_options(store):
    assert saved.load_options() == (1, "medium")
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "impossible"})
    assert saved.load_options() == (2, "medium")
    saved.save_options(2, "easy")
    assert saved.load_options() == (2, "easy")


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


def frames(app, surface, count):
    """count frames at 60 a second, drawn only at the end."""
    for _ in range(count):
        app.update(1 / 60)
    frame(app, surface)


def pos_of(app, index):
    x, y = layout.center_of(index)
    return (round(app.board_rect.x + x * app.scale), round(app.board_rect.y + y * app.scale))


def hover(app, pos):
    app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=(0, 0, 0)))


def click(app, pos):
    hover(app, pos)
    app.handle_event(pygame.event.Event(pygame.MOUSEBUTTONDOWN, pos=pos, button=1))


def press(app, key, char=""):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode=char, scancode=0))


def test_pointing_at_a_pit_shows_where_its_stones_go(screen):
    app = App(game)
    frame(app, screen)
    hover(app, pos_of(app, 2))
    frame(app, screen)
    view = app.view()
    assert view.active == 2
    assert view.preview.path == [3, 4, 5, 6]
    assert view.preview.again
    hover(app, pos_of(app, 9))
    assert app.view().active is None


def test_two_players_sow_and_the_turn_passes(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    assert app.match.players == 2
    click(app, pos_of(app, 2))
    frame(app, screen)
    assert app.readout() == "Green sows 4 stones from pit 3…"
    frames(app, screen, 120)
    assert app.readout() == "The last stone landed in Green’s store: Green goes again."
    click(app, pos_of(app, 0))
    frames(app, screen, 120)
    assert app.match.game.turn == "purple"
    assert app.readout() == "Purple’s turn."
    click(app, pos_of(app, 7))
    frames(app, screen, 120)
    assert app.match.game.turn == "green"
    assert saved.load_options() == (2, "medium")


def test_the_keyboard_moves_between_your_pits_and_sows(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.view().active == 0
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_RIGHT)
    assert app.view().active == 2
    assert app.readout().startswith("Pit 3: 4 stones, ending in your store: another turn. ")
    press(app, pygame.K_END)
    assert app.view().active == 5
    press(app, pygame.K_HOME)
    press(app, pygame.K_RETURN)
    frame(app, screen)
    assert app.match.last_move.pit == 0


def test_the_computer_answers_and_the_game_ends(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    frame(app, screen)
    assert app.match.level == "easy"
    for _ in range(400):
        if app.view().over:
            break
        view = app.view()
        if view.human_turn and view.playable:
            click(app, pos_of(app, view.playable[-1]))
        frames(app, screen, 20)
    # The last move can be long: up to 48 stones, a capture and a sweep.
    frames(app, screen, 900)
    view = app.view()
    assert view.over and app.result_shows(view)
    board = app.match.game.board
    assert board[6] + board[13] == 48
    assert app.readout().startswith(app.title(view))
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.match.game == play.new_game()


def test_a_computer_that_finds_no_pit_says_so(screen):
    class Rules:
        pass

    for name in ("pits_of", "store_of", "next_pit", "sow", "is_extra_turn", "opposite_pit", "capture", "is_over", "sweep", "winner"):
        setattr(Rules, name, staticmethod(getattr(game, name)))
    Rules.choose_move = staticmethod(lambda board, player, random: None)
    app = App(Rules)
    frame(app, screen)
    click(app, pos_of(app, 0))
    frames(app, screen, 200)
    assert app.readout() == "The computer can’t decide which pit to sow."


def test_the_starters_run_without_crashing(screen):
    import learn.mancala as starters

    app = App(starters)
    frames(app, screen, 5)
    click(app, pos_of(app, 2))
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_RETURN)
    frames(app, screen, 60)
    assert app.readout() == "You have no pit you can sow."
