import pygame
import pytest

from games.seabattle import game, saved
from games.seabattle import state as play
from games.seabattle.app import App
from games.seabattle.describe import cell_name, ship_with_length
from games.seabattle.drawing import draw_cells, draw_sea, fleet_problems, ship
from games.seabattle.model import FLEET, LEVELS, Cell, Score
from games.shared import storage

NO_TALLY = {level: Score() for level in LEVELS}
#: A fleet that fits: every ship across, two rows apart.
ROWS_APART = [ship(0, index * 2, length) for index, length in enumerate(FLEET)]


def always(value):
    return lambda: value


def start(level="hard"):
    return play.start_game(game, level, NO_TALLY, always(0.5))


def placed(state, fleet=ROWS_APART):
    for each in fleet:
        if each.direction != state.direction:
            state = play.turn(state)
        state = play.place(game, state, each.start)
    return state


def in_battle(level="hard"):
    return play.start_battle(placed(start(level)))


def test_a_fleet_is_placed_ship_by_ship_and_can_be_undone():
    state = start()
    assert state.phase == "placing" and state.player_fleet == ()
    assert fleet_problems(list(state.computer_fleet)) == []
    state = play.place(game, state, Cell(1, 1))
    assert state.player_fleet == (ship(1, 1, 5),)
    assert play.place(game, state, Cell(2, 2)) is state, "touching at a corner"
    assert play.place(game, state, Cell(7, 5)) is state, "off the grid"
    state = play.turn(state)
    state = play.place(game, state, Cell(9, 3))
    assert state.player_fleet[-1] == ship(9, 3, 4, "down")
    assert play.undo(state).player_fleet == (ship(1, 1, 5),)
    assert play.start_battle(state) is state, "the fleet isn't complete"


def test_random_places_a_whole_fleet_and_the_battle_starts():
    state = play.random_placement(game, start(), always(0.3))
    assert len(state.player_fleet) == len(FLEET)
    assert fleet_problems(list(state.player_fleet)) == []
    assert play.next_ship(state, Cell(0, 0)) is None
    battle = play.start_battle(state)
    assert battle.phase == "battle"
    assert play.whose_turn(game, battle) == "player"
    assert play.random_placement(game, battle) is battle
    assert play.turn(battle) is battle


def test_you_fire_first_then_take_turns_and_never_twice_at_a_square():
    state = play.fire(game, in_battle(), Cell(0, 0))
    assert state.player_shots == (Cell(0, 0),)
    assert play.whose_turn(game, state) == "computer"
    assert play.fire(game, state, Cell(1, 0)) is state
    state = play.computer_fire(game, state, Cell(0, 0))
    assert play.shot_result(game, state.player_fleet, state.computer_shots, Cell(0, 0)) == "hit"
    assert play.fire(game, state, Cell(0, 0)) is state
    assert play.fire(game, state, Cell(10, 0)) is state
    assert play.choose_level(game, state, "easy") is state, "not during a battle"


def test_sinking_every_ship_wins_and_counts_for_the_level():
    state = in_battle("easy")
    targets = [cell for each in state.computer_fleet for cell in game.ship_cells(each)]
    water = [cell for cell in play.ALL_CELLS if cell not in targets]
    for index, cell in enumerate(targets):
        state = play.fire(game, state, cell)
        if index < len(targets) - 1:
            state = play.computer_fire(game, state, water[index])
    assert play.winner_of(game, state) == "player"
    assert play.whose_turn(game, state) is None
    assert state.tally == {**NO_TALLY, "easy": Score(wins=1)}
    assert play.shot_result(game, state.computer_fleet, state.player_shots, targets[-1]) == "sunk"
    again = play.new_game(game, play.choose_level(game, state, "hard"), always(0.1))
    assert (again.phase, again.level, again.tally, again.player_shots) == ("placing", "hard", state.tally, ())


def test_the_computer_can_win_too():
    state = in_battle()
    mine = [cell for each in state.player_fleet for cell in game.ship_cells(each)]
    free = [cell for cell in play.ALL_CELLS if cell not in [c for each in state.computer_fleet for c in game.ship_cells(each)]]
    for index, cell in enumerate(mine):
        state = play.computer_fire(game, play.fire(game, state, free[index]), cell)
    assert play.winner_of(game, state) == "computer"
    assert state.tally["hard"] == Score(losses=1)


def test_easy_fires_anywhere_free():
    shots = [cell for cell in play.ALL_CELLS if cell != Cell(7, 7)]
    assert play.computer_target(game, ROWS_APART, shots, "easy") == Cell(7, 7)
    assert play.computer_target(game, ROWS_APART, list(play.ALL_CELLS), "easy") is None


def test_hard_hunts_around_a_hit_and_follows_the_line():
    fleet = [ship(3, 3, 4)]
    assert play.computer_target(game, fleet, [Cell(4, 3)], "hard", always(0)) in {Cell(3, 3), Cell(5, 3), Cell(4, 2), Cell(4, 4)}
    for random in (0, 0.5, 0.99):
        assert play.computer_target(game, fleet, [Cell(4, 3), Cell(5, 3)], "hard", always(random)) in {Cell(3, 3), Cell(6, 3)}


def test_hard_fires_at_every_other_square_and_skips_squares_next_to_a_sunk_ship():
    fleet = [ship(0, 0, 2)]
    sunk = [Cell(0, 0), Cell(1, 0)]
    for random in (0, 0.3, 0.6, 0.99):
        cell = play.computer_target(game, fleet, sunk, "hard", always(random))
        assert (cell.col + cell.row) % 2 == 0
        assert not game.touches_fleet([cell], fleet)


def test_drawings_show_fleets_and_shots():
    sea = draw_sea([ship(0, 0, 2), ship(3, 1, 2, "down")], [Cell(0, 0), Cell(5, 5)], [Cell(9, 9)])
    assert sea.split("\n")[:3] == ["  0 1 2 3 4 5 6 7 8 9", "0 x a . . . . . . . .", "1 . . . b . . . . . ."]
    assert sea.split("\n")[6].endswith("o . . . .")
    assert sea.split("\n")[-1].endswith("*")
    assert draw_cells([Cell(1, 0)]).split("\n")[1] == "0 . * . . . . . . . ."
    assert fleet_problems([ship(0, 0, 2), ship(2, 1, 2), ship(9, 9, 2)]) == ["ships 1 and 2 touch", "ship 3 is off the grid"]
    assert cell_name(Cell(2, 3)) == "C4"
    assert ship_with_length(0) == "carrier (5 squares)"


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_starts_on_hard_with_no_games(store):
    assert saved.load_tally() == NO_TALLY
    assert saved.load_level() == "hard"


def test_saved_keeps_what_makes_sense(store):
    storage.save(saved.TALLY_KEY, {"easy": {"wins": 3, "losses": -2}, "hard": "lots"})
    storage.save(saved.LEVEL_KEY, "impossible")
    assert saved.load_tally() == {**NO_TALLY, "easy": Score(wins=3)}
    assert saved.load_level() == "hard"
    saved.save_tally({"easy": Score(1, 2), "hard": Score(3, 4)})
    saved.save_level("easy")
    assert saved.load_tally() == {"easy": Score(1, 2), "hard": Score(3, 4)}
    assert saved.load_level() == "easy"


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


def square(app, side, cell):
    rect = app.own_rect if side == "own" else app.target_rect
    return (rect.x + app.margin + cell.col * app.cell + app.cell // 2, rect.y + app.margin + cell.row * app.cell + app.cell // 2)


def test_placing_with_the_mouse_shows_where_a_ship_goes(screen):
    app = App(game)
    frame(app, screen)
    assert app.readout() == "Place your carrier (5 squares): pick the square for its left end."
    move(app, square(app, "own", Cell(7, 0)))
    assert app.readout() == "The carrier doesn’t fit there: it would stick out of the grid."
    click(app, square(app, "own", Cell(1, 1)))
    frame(app, screen)
    assert app.state.player_fleet == (ship(1, 1, 5),)
    assert app.ghost() is None, "the next ship waits for the mouse to move"
    move(app, square(app, "own", Cell(2, 2)))
    assert app.readout() == "The cruiser can’t go there: ships can’t touch, not even at a corner."
    press(app, pygame.K_r)
    frame(app, screen)
    assert app.state.direction == "down"
    assert app.readout() == "The cruiser can’t go there: ships can’t touch, not even at a corner."
    move(app, (0, 0))
    assert app.cursor is None
    assert app.readout() == "Place your cruiser (4 squares): pick the square for its top end."


def test_placing_and_firing_with_the_keyboard(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_DOWN)
    assert app.readout() == "E5: press Enter to place your carrier here, or R to turn it."
    for _ in range(4):
        press(app, pygame.K_LEFT)
    press(app, pygame.K_RETURN)
    assert app.state.player_fleet == (ship(0, 4, 5),)
    assert app.readout() == "The cruiser can’t go there: ships can’t touch, not even at a corner."
    click(app, app.random_button.rect.center)
    frame(app, screen)
    assert len(app.state.player_fleet) == len(FLEET)
    assert app.readout() == "Your fleet is ready. Start the battle, or change it with Random or Undo."
    click(app, app.start_button.rect.center)
    frame(app, screen)
    assert app.readout() == "The battle is on! Fire at the enemy waters: click a square, or use the arrow keys and Enter."
    press(app, pygame.K_RETURN)
    assert app.shown_cursor("target") == (Cell(4, 4), "aim")
    press(app, pygame.K_RETURN)
    assert app.state.player_shots == (Cell(4, 4),)
    assert app.readout().endswith("The computer is aiming…")
    while app.view().turn == "computer":
        frame(app, screen, 0.1)
    press(app, pygame.K_UP)
    assert app.readout().startswith("Aiming at E4. You fired at E5")
    press(app, pygame.K_DOWN)
    assert app.readout().startswith("Aiming at E5. You fired at E5")
    assert app.shown_cursor("target") == (Cell(4, 4), "taken")
    press(app, pygame.K_RETURN)
    assert app.state.player_shots == (Cell(4, 4),), "not twice at a square"
    press(app, pygame.K_LEFT)
    assert app.readout().startswith("Aiming at D5. You fired at E5")


def test_the_computer_answers_after_a_moment_and_a_game_ends(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[0].rect.center)
    assert app.state.level == "easy" and saved.load_level() == "easy"
    click(app, app.random_button.rect.center)
    frame(app, screen)
    click(app, app.start_button.rect.center)
    frame(app, screen)
    targets = [cell for each in app.state.computer_fleet for cell in game.ship_cells(each)]
    click(app, square(app, "target", targets[0]))
    frame(app, screen)
    assert len(app.state.computer_shots) == 0
    assert app.readout() == f"You fired at {cell_name(targets[0])}: a hit! The computer is aiming…"
    for _ in range(40):
        frame(app, screen)
    assert len(app.state.computer_shots) == 1
    for cell in targets[1:]:
        while app.view().turn == "computer":
            frame(app, screen, 0.1)
        if app.view().winner:
            break
        click(app, square(app, "target", cell))
        frame(app, screen)
    winner = app.view().winner
    assert winner is not None
    score = app.state.tally["easy"]
    assert score.wins + score.losses == 1
    assert saved.load_tally()["easy"] == score
    assert not app.result_shows()
    for _ in range(45):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.state.phase == "placing" and app.state.player_shots == ()


def test_a_computer_that_finds_no_square_says_so(screen):
    app = App(learner_rules(computer_shot=lambda shots, random=None: None))
    app.choose_level("easy")
    app.random_fleet()
    app.start_battle()
    frame(app, screen)
    click(app, square(app, "target", Cell(0, 0)))
    for _ in range(45):
        frame(app, screen)
    assert app.readout().endswith("The computer can’t find a square to fire at.")


def test_the_game_runs_on_starters(screen):
    from learn import seabattle as starters

    app = App(starters)
    for _ in range(3):
        frame(app, screen)
    click(app, app.random_button.rect.center)
    frame(app, screen)
    click(app, app.start_button.rect.center)
    frame(app, screen)
    for _ in range(3):
        click(app, square(app, "target", Cell(0, 0)))
        for _ in range(45):
            frame(app, screen)
    assert app.state.player_shots == (Cell(0, 0),) * 3, "with the starters, you can fire at a square again"
    assert app.state.computer_shots == (Cell(0, 0),) * 3, "and the computer fires at A1 every time"
    assert app.readout() == "You fired at A1: a miss. The computer fired at A1 and missed."


def learner_rules(**changed):
    """The finished functions, with some swapped for a learner's."""

    class Rules:
        pass

    names = ["ship_cells", "fits_on_grid", "touches_fleet", "random_fleet", "has_cell", "ship_at", "is_sunk", "ships_left", "fleet_sunk", "computer_shot", "cells_around"]
    for name in names:
        setattr(Rules, name, staticmethod(changed.get(name, getattr(game, name))))
    return Rules
