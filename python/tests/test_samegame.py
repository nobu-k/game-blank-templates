from games.samegame import game
from games.samegame import state as play
from games.samegame.drawing import board_from, draw
from games.samegame.model import COLS, ROWS, Cell


def test_create_board_fills_the_board_with_unique_tiles():
    tiles = [tile for column in play.create_board(game, 3) for tile in column]
    assert len(tiles) == COLS * ROWS
    assert len({tile.id for tile in tiles}) == COLS * ROWS
    assert {tile.color for tile in tiles} == {0, 1, 2}


def test_remove_tiles_drops_and_closes_up():
    board = board_from("""
1 . 2
0 0 0
""")
    after = play.remove_tiles(game, board, game.group_at(board, Cell(1, 0)))
    assert draw(after) == "1 2"


def test_a_whole_game_keeps_every_tile_accounted_for():
    state = play.start_game(4, play.create_board(game, 4), {3: 0, 4: 0, 5: 0})
    while game.has_moves(state.present.board):
        board = state.present.board
        cell = next(Cell(c, r) for c, column in enumerate(board) for r in range(len(column)) if game.is_removable(game.group_at(board, Cell(c, r))))
        before = game.count_tiles(board)
        size = len(game.group_at(board, cell))
        state = play.remove(game, state, cell)
        assert game.count_tiles(state.present.board) == before - size
        assert all(state.present.board)
    assert state.best[4] == state.present.score


def test_undo_and_restart():
    board = board_from("""
0 0 0
1 1 1
""")
    start = play.start_game(3, board, {3: 0, 4: 0, 5: 0})
    first = play.remove(game, start, Cell(0, 0))
    second = play.remove(game, first, Cell(0, 0))
    assert second.present.score == 1002 and second.present.is_record
    assert game.undo(second).present == first.present
    assert play.restart(second).present == start.present
