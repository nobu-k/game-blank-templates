import random

import pygame
import pytest

from games.checkers import game, saved
from games.checkers import state as play
from games.checkers.app import App
from games.checkers.drawing import board_from, draw
from games.checkers.model import DRAW_TURNS, Cell, Move, Piece
from games.shared import storage

TWO_PLAYERS = (2, "easy")


def at(col, row):
    return Cell(col, row)


def with_board(board, turn="yellow", options=TWO_PLAYERS):
    from dataclasses import replace

    return replace(play.start_game(game, *options), board=board, turn=turn)


def move(state, from_, to):
    """Picks the piece on from_ and then the square to, like two clicks."""
    picked = play.pick(game, state, from_)
    return play.pick(game, picked, to)


def play_out(levels, random_number):
    """Plays a whole game between two computer levels, and returns the end."""
    from dataclasses import replace

    state = play.start_game(game, 2, "easy")
    moves = 0
    while not play.is_over(game, state):
        moves += 1
        assert moves <= 1000, "the game never ends"
        found = play.computer_move(game, replace(state, level=levels[state.turn]), random_number)
        assert found is not None, f"{state.turn} found no move"
        assert found in play.current_moves(game, state)
        state = play.drop(game, state, found.from_, found.to)
    return state


#: Yellow can jump twice in a row from Cell(2, 7).
DOUBLE_JUMP = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. b . . . . . .
. . . . . . . .
. b . . . . . b
. . y . . . y .
""")


def test_start_game_sets_up_twelve_pieces_each_yellow_to_move():
    state = play.start_game(game, *TWO_PLAYERS)
    assert draw(state.board) == "\n".join([
        ". b . b . b . b",
        "b . b . b . b .",
        ". b . b . b . b",
        ". . . . . . . .",
        ". . . . . . . .",
        "y . y . y . y .",
        ". y . y . y . y",
        "y . y . y . y .",
    ])
    assert game.count_pieces(state.board) == {"yellow": 12, "blue": 12}
    assert state.turn == "yellow"
    assert len(play.current_moves(game, state)) == 7


def test_picks_up_a_piece_of_the_player_to_move_and_moves_it():
    start = play.start_game(game, *TWO_PLAYERS)
    picked = play.pick(game, start, at(2, 5))
    assert picked.picked == at(2, 5)
    assert play.pick(game, start, at(1, 2)) is start

    moved = play.pick(game, picked, at(3, 4))
    assert draw(moved.board).split("\n")[4:6] == [". . . y . . . .", "y . . . y . y ."]
    assert moved.turn == "blue"
    assert moved.picked is None
    last = moved.last_move
    assert (last.player, last.move, last.taken, last.crowned, last.count) == ("yellow", Move(at(2, 5), at(3, 4), None), None, False, 1)


def test_puts_the_piece_down_on_a_square_it_cant_move_to_or_picks_another():
    picked = play.pick(game, play.start_game(game, *TWO_PLAYERS), at(2, 5))
    assert play.pick(game, picked, at(4, 5)).picked == at(4, 5)
    assert play.pick(game, picked, at(2, 3)).picked is None
    assert play.let_go(picked).picked is None


def test_makes_a_jump_and_the_same_piece_jumps_on_while_it_can():
    state = with_board(DOUBLE_JUMP)
    # Jumping is a must: the piece that can't jump has no move.
    assert play.current_moves(game, state) == [Move(at(2, 7), at(0, 5), at(1, 6))]

    first = move(state, at(2, 7), at(0, 5))
    assert draw(first.board).split("\n")[4:] == [". b . . . . . .", "y . . . . . . .", ". . . . . . . b", ". . . . . . y ."]
    assert first.turn == "yellow"
    assert first.chain == at(0, 5)
    assert first.picked == at(0, 5)
    assert first.last_move.taken == Piece("blue", False)

    # In the middle of a jump, no other piece may move.
    assert play.pick(game, first, at(6, 7)) is first
    assert play.let_go(first) is first

    second = play.pick(game, first, at(2, 3))
    assert second.turn == "blue"
    assert second.chain is None
    assert game.count_pieces(second.board) == {"yellow": 2, "blue": 1}


def test_crowns_a_piece_on_the_far_row_which_ends_its_turn():
    # As a king, it could jump on over Cell(2, 1), but not now.
    board = board_from("""
    . . . . . . . .
    . . b . b . . .
    . . . . . y . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    b . . . . . . .
    """)
    crowned = move(with_board(board), at(5, 2), at(3, 0))
    assert draw(crowned.board).split("\n")[0] == ". . . Y . . . ."
    assert crowned.last_move.crowned
    assert crowned.turn == "blue"
    assert crowned.chain is None


def test_takes_drops_of_a_dragged_piece_and_ignores_drops_where_it_cant_go():
    start = play.start_game(game, *TWO_PLAYERS)
    assert play.drop(game, start, at(0, 5), at(1, 4)).turn == "blue"
    missed = play.drop(game, start, at(0, 5), at(0, 4))
    assert missed.board is start.board
    assert missed.picked == at(0, 5)


def test_lets_only_the_computer_move_for_blue_with_1_player():
    start = play.start_game(game, 1, "easy")
    blue_turn = move(start, at(2, 5), at(3, 4))
    assert play.pick(game, blue_turn, at(1, 2)) is blue_turn
    reply = Move(at(1, 2), at(0, 3), None)
    after = play.computer(game, blue_turn, reply)
    assert after.turn == "yellow"
    assert play.computer(game, after, reply) is after
    assert play.computer(game, blue_turn, Move(at(1, 2), at(5, 5), None)) is blue_turn


def test_ends_when_the_player_to_move_has_no_piece_or_no_move():
    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . b . . .
    . . . y . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    """)
    over = move(with_board(board), at(3, 4), at(5, 2))
    assert not play.has_pieces(over.board, "blue")
    assert play.winner_of(game, over) == "yellow"
    assert play.is_over(game, over)
    assert play.current_moves(game, over) == []
    assert play.pick(game, over, at(5, 2)) is over

    stuck = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . b . . .
    . . . . . b . b
    . . . . . . y .
    """)
    assert game.winner(stuck, "yellow") == "blue"
    assert play.winner_of(game, with_board(stuck)) == "blue"


def test_calls_a_draw_after_many_turns_with_only_kings_moving_and_no_capture():
    board = board_from("""
    . . . . . . . B
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    Y . . . . . . .
    """)
    state = with_board(board)
    yellow = [at(0, 7), at(1, 6)]
    blue = [at(7, 0), at(6, 1)]
    for turn in range(DRAW_TURNS):
        assert not play.is_draw(state)
        a, b = (0, 1) if turn % 4 < 2 else (1, 0)
        pieces = yellow if state.turn == "yellow" else blue
        state = move(state, pieces[a], pieces[b])
    assert state.quiet_turns == DRAW_TURNS
    assert play.is_draw(state)
    assert play.winner_of(game, state) is None
    assert play.is_over(game, state)


def test_starts_over_on_a_new_game_or_new_options():
    played = move(play.start_game(game, *TWO_PLAYERS), at(2, 5), at(3, 4))
    for after in [play.new_game(game, played), play.choose_players(game, played, 1), play.choose_level(game, played, "medium")]:
        assert after.board == play.start_game(game, *TWO_PLAYERS).board
        assert after.turn == "yellow"
        assert after.last_move is None
    assert play.choose_players(game, played, 1).players == 1
    assert play.choose_level(game, played, "medium").level == "medium"


def always(value):
    return lambda: value


def computer(board, level):
    return with_board(board, "blue", (1, level))


def test_easy_plays_any_legal_move():
    board = play.start_game(game, *TWO_PLAYERS).board
    moves = game.legal_moves(board, "blue")
    assert play.computer_move(game, computer(board, "easy"), always(0)) == moves[0]
    assert play.computer_move(game, computer(board, "easy"), always(0.99)) == moves[6]


def test_medium_keeps_its_pieces_out_of_reach():
    # Moving to Cell(2, 3) would let yellow jump it.
    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . b . . . . . .
    . . . . . . . .
    . . . y . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    """)
    assert play.computer_move(game, computer(board, "medium"), always(0.99)) == Move(at(1, 2), at(0, 3), None)
    assert play.computer_move(game, computer(board, "easy"), always(0.99)) == Move(at(1, 2), at(2, 3), None)


def test_goes_on_jumping_in_the_middle_of_a_jump_on_to_more_jumps_on_medium():
    from dataclasses import replace

    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . b . . . .
    . . y . y . . .
    . . . . . . . .
    . . . . . . y .
    . . . . . . . .
    . . . . . . . .
    """)
    state = replace(computer(board, "medium"), chain=at(3, 2))
    for value in [0, 0.99]:
        assert play.computer_move(game, state, always(value)).to == at(5, 4)


def test_finds_no_move_when_there_is_none():
    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . y
    . . . . y . y .
    """)
    for level in ["easy", "medium"]:
        assert play.computer_move(game, computer(board, level)) is None


def test_plays_whole_games_to_the_end_and_medium_beats_easy_most_of_the_time():
    numbers = random.Random(7)
    medium_wins = 0
    for _ in range(20):
        end = play_out({"yellow": "medium", "blue": "easy"}, numbers.random)
        medium_wins += play.winner_of(game, end) == "yellow"
    assert medium_wins >= 15
    assert play.is_over(game, play_out({"yellow": "easy", "blue": "easy"}, numbers.random))


def test_board_from_and_draw_read_each_other_with_marks():
    drawing = ". y\nB ."
    assert draw(board_from(drawing)) == drawing
    assert draw(board_from(drawing), [("*", [at(0, 0)])]) == "* y\nB ."
    assert draw([[3, "y"]]) == "? ?"
    assert draw(None) == "None"


class Learner:
    """The finished functions, with some of them swapped for a learner's."""

    NAMES = ("is_dark_square", "start_board", "piece_at", "forward_directions", "simple_moves", "jumps_from",
             "apply_move", "legal_moves", "winner", "count_pieces", "choose_move")

    def __init__(self, **swapped):
        for name in self.NAMES:
            setattr(self, name, swapped.get(name, getattr(game, name)))


def test_what_a_learners_function_returns_is_checked_with_a_clear_message():
    with pytest.raises(TypeError, match="start_board returned None instead of a board of 8 rows of 8 squares"):
        play.start_game(Learner(start_board=lambda: None), 1, "easy")
    with pytest.raises(TypeError, match="start_board returned a board with 'b' on a square, which isn't a Piece or None"):
        play.start_game(Learner(start_board=lambda: [["b"] * 8] * 8), 1, "easy")
    start = play.start_game(game, *TWO_PLAYERS)
    with pytest.raises(TypeError, match="legal_moves returned None instead of a list of moves"):
        play.current_moves(Learner(legal_moves=lambda board, player: None), start)
    with pytest.raises(TypeError, match=r"legal_moves returned a list with \(Cell\(col=0, row=5\), Cell\(col=1, row=4\)\) in it, which isn't a Move"):
        play.current_moves(Learner(legal_moves=lambda board, player: [(at(0, 5), at(1, 4))]), start)
    with pytest.raises(TypeError, match="apply_move returned None instead of a board"):
        move(start, at(2, 5), at(3, 4)) and play.pick(Learner(apply_move=lambda board, move: None), play.pick(game, start, at(2, 5)), at(3, 4))
    with pytest.raises(TypeError, match="winner returned 'Y'"):
        play.winner_of(Learner(winner=lambda board, player: "Y"), start)


def test_plain_tuples_from_a_learner_count_as_pieces_cells_and_moves():
    def tuples(board, player):
        return [((move.from_.col, move.from_.row), (move.to.col, move.to.row), None) for move in game.legal_moves(board, player)]

    learner = Learner(start_board=lambda: [[tuple(square) if square else None for square in row] for row in game.start_board()], legal_moves=tuples)
    start = play.start_game(learner, *TWO_PLAYERS)
    assert start.board == game.start_board()
    assert play.current_moves(learner, start)[0] == Move(at(0, 5), at(1, 4), None)


def test_moves_off_the_board_are_left_out():
    wild = Learner(legal_moves=lambda board, player: [Move(at(0, 5), at(-1, 4), None)])
    start = play.start_game(game, *TWO_PLAYERS)
    assert play.current_moves(wild, start) == []
    assert play.computer_move(wild, computer(start.board, "easy"), always(0)) is None


def test_an_apply_move_that_changes_the_board_it_gets_still_works():
    def in_place(board, move):
        board[move.to.row][move.to.col] = board[move.from_.row][move.from_.col]
        board[move.from_.row][move.from_.col] = None
        return board

    start = play.start_game(game, *TWO_PLAYERS)
    after = move(start, at(2, 5), at(3, 4))
    learner = Learner(apply_move=in_place)
    after = play.pick(learner, play.pick(learner, start, at(2, 5)), at(3, 4))
    assert draw(after.board).split("\n")[4] == ". . . y . . . ."
    assert start.board == game.start_board()


@pytest.fixture
def store(tmp_path, monkeypatch):
    path = tmp_path / "python.json"
    monkeypatch.setattr(storage, "PATH", path)
    return path


def test_saved_starts_with_one_player_on_easy(store):
    assert saved.load_options() == (1, "easy")


def test_saved_keeps_what_makes_sense_and_drops_the_rest(store):
    storage.save(saved.OPTIONS_KEY, {"players": 2, "level": "impossible"})
    assert saved.load_options() == (2, "easy")
    storage.save(saved.OPTIONS_KEY, "lots")
    assert saved.load_options() == (1, "easy")


def test_saved_reads_back_what_it_saved(store):
    saved.save_options(1, "medium")
    assert saved.load_options() == (1, "medium")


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


def mouse(app, kind, pos, buttons=(0, 0, 0)):
    if kind == "move":
        app.handle_event(pygame.event.Event(pygame.MOUSEMOTION, pos=pos, rel=(0, 0), buttons=buttons))
    else:
        app.handle_event(pygame.event.Event(kind, pos=pos, button=1))


def click(app, pos):
    mouse(app, "move", pos)
    mouse(app, pygame.MOUSEBUTTONDOWN, pos)
    mouse(app, pygame.MOUSEBUTTONUP, pos)


def click_cell(app, cell):
    click(app, app.square_rect(cell).center)


def press(app, key):
    app.handle_event(pygame.event.Event(pygame.KEYDOWN, key=key, mod=0, unicode="", scancode=0))


def test_two_players_play_a_whole_game_with_the_mouse(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.players == 2
    assert app.readout() == "Yellow goes first."
    click_cell(app, at(2, 5))
    frame(app, screen)
    assert app.readout() == "Click a marked square, or drag the piece there. Yellow goes first."
    click_cell(app, at(3, 4))
    frame(app, screen)
    assert app.readout() == "Yellow moved. Blue’s turn."
    numbers = random.Random(5)
    turns = 0
    while not play.is_over(game, app.state):
        turns += 1
        assert turns < 1000
        moves = play.current_moves(game, app.state)
        chosen = numbers.choice(moves)
        if app.state.picked != chosen.from_:
            click_cell(app, chosen.from_)
        click_cell(app, chosen.to)
        frame(app, screen)
    assert app.readout().startswith(app.title())
    for _ in range(60):
        frame(app, screen)
    assert app.result_shows()
    click(app, app.again_button.rect.center)
    frame(app, screen)
    assert app.board == game.start_board()
    assert saved.load_options() == (2, "easy")


def test_a_piece_can_be_dragged_and_slides_back_from_where_it_cant_go(screen):
    app = App(game)
    frame(app, screen)
    start = app.square_rect(at(2, 5)).center
    mouse(app, pygame.MOUSEBUTTONDOWN, start)
    for step in range(1, 6):
        mouse(app, "move", (start[0] + step * 4, start[1] - step * 4), (1, 0, 0))
    frame(app, screen)
    assert app.state.picked == at(2, 5)
    assert app.drag is not None
    wrong = app.square_rect(at(2, 3)).center
    mouse(app, "move", wrong, (1, 0, 0))
    mouse(app, pygame.MOUSEBUTTONUP, wrong)
    frame(app, screen)
    assert app.state.last_move is None
    assert app.returning is not None

    mouse(app, pygame.MOUSEBUTTONDOWN, start)
    target = app.square_rect(at(1, 4)).center
    mouse(app, "move", target, (1, 0, 0))
    assert app.readout().startswith("Move to row 5, column 2. ")
    mouse(app, pygame.MOUSEBUTTONUP, target)
    frame(app, screen)
    assert app.state.last_move.move == Move(at(2, 5), at(1, 4), None)
    assert app.dropped == (at(2, 5), at(1, 4))
    assert app.readout() == "You moved. The computer is thinking…"


def test_the_keyboard_cursor_picks_up_and_moves_a_piece(screen):
    app = App(game)
    frame(app, screen)
    press(app, pygame.K_RIGHT)
    assert app.cursor == at(0, 5)
    assert app.readout().startswith("Row 6, column 1: a yellow piece. ")
    press(app, pygame.K_RETURN)
    assert app.state.picked == at(0, 5)
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_UP)
    assert app.readout().startswith("Row 5, column 2: move here. ")
    press(app, pygame.K_ESCAPE)
    assert app.state.picked is None
    press(app, pygame.K_DOWN)
    press(app, pygame.K_LEFT)
    press(app, pygame.K_SPACE)
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_UP)
    press(app, pygame.K_RETURN)
    assert app.state.last_move.move == Move(at(0, 5), at(1, 4), None)
    for _ in range(10):
        press(app, pygame.K_UP)
    assert app.cursor == at(1, 0)


def test_the_computer_answers_after_a_moment_and_jumps_on(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.level_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.level == "medium"
    from dataclasses import replace

    board = board_from("""
    . . . . . . . .
    . . . . . . . .
    . . . b . . . .
    . . . . . . . .
    . . . . . y . .
    . . . . . . y .
    . . . . . . . .
    y . . . . . . .
    """)
    app.state = replace(app.state, board=board)
    frame(app, screen)
    click_cell(app, at(5, 4))
    click_cell(app, at(4, 3))
    frame(app, screen)
    assert app.readout() == "You moved. The computer is thinking…"
    for _ in range(50):
        frame(app, screen)
    assert app.state.chain == at(5, 4)
    assert app.readout() == "The computer took a yellow piece. It jumps on…"
    for _ in range(50):
        frame(app, screen)
    assert app.state.turn == "yellow"
    assert app.state.last_move.player == "blue"
    assert app.readout() == "The computer took a yellow piece. Your turn."
    assert game.count_pieces(app.board) == {"yellow": 1, "blue": 1}


def test_the_readout_counts_down_to_a_draw_and_then_calls_it(screen):
    from dataclasses import replace

    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    board = board_from("""
    . . . . . . . B
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    . . . . . . . .
    Y . . . . . . .
    """)
    app.state = replace(app.state, board=board, quiet_turns=DRAW_TURNS - 11)
    frame(app, screen)
    click_cell(app, at(0, 7))
    click_cell(app, at(1, 6))
    frame(app, screen)
    assert app.readout() == "Yellow moved. Blue’s turn. A draw in 10 turns without a capture."
    app.state = replace(app.state, quiet_turns=DRAW_TURNS)
    for _ in range(60):
        frame(app, screen)
    assert app.readout() == "It’s a draw. 40 turns without a capture, with only kings moving."
    assert app.result_shows()
    press(app, pygame.K_RETURN)
    assert app.board == game.start_board()


def test_level_buttons_do_nothing_with_two_players(screen):
    app = App(game)
    frame(app, screen)
    click(app, app.player_buttons[1].rect.center)
    frame(app, screen)
    click(app, app.level_buttons[1].rect.center)
    frame(app, screen)
    assert app.state.level == "easy"


def test_a_computer_without_a_move_says_so(screen):
    app = App(Learner(choose_move=lambda board, player, random: None))
    frame(app, screen)
    click(app, app.level_buttons[1].rect.center)
    frame(app, screen)
    click_cell(app, at(2, 5))
    click_cell(app, at(3, 4))
    for _ in range(50):
        frame(app, screen)
    assert app.readout() == "You moved. The computer can’t find a move."


def test_the_starters_run_without_crashing(screen):
    import learn.checkers as starters

    app = App(starters)
    for _ in range(3):
        frame(app, screen)
    assert app.readout() == "You have no move."
    assert app.board == [[None] * 8 for _ in range(8)]
    click_cell(app, at(2, 5))
    press(app, pygame.K_RIGHT)
    press(app, pygame.K_RETURN)
    press(app, pygame.K_ESCAPE)
    for _ in range(50):
        frame(app, screen)
    assert app.state.last_move is None
