"""The steps of SameGame, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.samegame.drawing import board_from, draw
from games.samegame.model import Cell, GameState, Tile, Turn
from games.shared.checks import Step, check


def on_board(board):
    return [("board (row 0 is the bottom row)", draw(board))]


def describe_cells(cells) -> str:
    """One cell per line, sorted, because their order doesn't matter."""
    return "\n".join(sorted(repr(Cell(*cell)) for cell in cells)) or "an empty list"


def describe_group_on(board):
    return lambda group: f"{draw(board, list(group))}\n({len(group)} in the list)"


a, b, c = Tile(0, 1), Tile(1, 2), Tile(2, 1)


def describe_names(tiles) -> str:
    return "[" + ", ".join("abc"[tile.id] for tile in tiles) + "]"


SMALL = board_from("""
3 . 0
0 1 2
""")

MIXED = board_from("""
2 1 0 1
0 1 1 2
1 1 0 1
""")

WINDING = board_from("""
1 1 1 0 1
1 0 1 0 1
1 0 1 1 1
0 0 2 2 0
""")


def turn(score: int) -> Turn:
    return Turn(SMALL, score, False)


PLAYED = GameState(4, {3: 0, 4: 99, 5: 0}, (turn(0), turn(4)), turn(13))
FRESH = GameState(4, {3: 0, 4: 99, 5: 0}, (), turn(0))


def describe_state(state: GameState) -> str:
    past = ", ".join(str(each.score) for each in state.past) or "none"
    return f"past scores: {past}\npresent score: {state.present.score}\nbest score: {state.best[4]}"


def random_color_checks(rules):
    return [
        check("random_color(4, lambda: 0)", lambda: rules.random_color(4, lambda: 0), "0"),
        check("random_color(4, lambda: 0.5)", lambda: rules.random_color(4, lambda: 0.5), "2"),
        check("random_color(4, lambda: 0.99)", lambda: rules.random_color(4, lambda: 0.99), "3"),
        check("random_color(3, lambda: 0.5)", lambda: rules.random_color(3, lambda: 0.5), "1"),
    ]


def tile_at_checks(rules):
    def find(col, row, expected):
        return check(f"tile_at(board, Cell({col}, {row}))", lambda: rules.tile_at(SMALL, Cell(col, row)), expected, repr, on_board(SMALL))

    return [
        find(0, 0, repr(SMALL[0][0])),
        find(2, 1, repr(SMALL[2][1])),
        find(1, 1, "None"),
        find(-1, 0, "None"),
        find(99, 0, "None"),
        find(0, -1, "None"),
    ]


def remove_from_column_checks(rules):
    def unchanged():
        column = [a, b, c]
        rules.remove_from_column(column, [b])
        return column

    return [
        check("remove_from_column([a, b, c], [b])", lambda: rules.remove_from_column([a, b, c], [b]), "[a, c]", describe_names),
        check("remove_from_column([a, b, c], [a]), where a and c have the same color", lambda: rules.remove_from_column([a, b, c], [a]), "[b, c]", describe_names),
        check("remove_from_column([a, b], [a, b, c])", lambda: rules.remove_from_column([a, b], [a, b, c]), "[]", describe_names),
        check("remove_from_column([a, b], [c])", lambda: rules.remove_from_column([a, b], [c]), "[a, b]", describe_names),
        check("column after remove_from_column(column, [b])", unchanged, "[a, b, c]", describe_names),
    ]


def neighbors_of_checks(rules):
    return [
        check("neighbors_of(Cell(2, 3))", lambda: rules.neighbors_of(Cell(2, 3)), describe_cells([Cell(1, 3), Cell(3, 3), Cell(2, 2), Cell(2, 4)]), describe_cells),
        check("neighbors_of(Cell(0, 0))", lambda: rules.neighbors_of(Cell(0, 0)), describe_cells([Cell(-1, 0), Cell(1, 0), Cell(0, -1), Cell(0, 1)]), describe_cells),
    ]


def matching_neighbors_checks(rules):
    def find(cell, expected):
        return check(f"matching_neighbors(board, {cell!r})", lambda: rules.matching_neighbors(MIXED, cell), describe_cells(expected), describe_cells, on_board(MIXED))

    return [
        find(Cell(1, 1), [Cell(2, 1), Cell(1, 0), Cell(1, 2)]),
        find(Cell(0, 0), [Cell(1, 0)]),
        find(Cell(3, 2), []),
    ]


def group_at_checks(rules):
    def find(board, cell, expected, size):
        return check(f"group_at(board, {cell!r})", lambda: rules.group_at(board, cell), f"{expected}\n({size} in the list)", describe_group_on(board), on_board(board))

    return [
        find(MIXED, Cell(0, 0), ". 1 . .\n. 1 1 .\n1 1 . .", 5),
        find(WINDING, Cell(0, 1), "1 1 1 . 1\n1 . 1 . 1\n1 . 1 1 1\n. . . . .", 11),
        find(MIXED, Cell(3, 0), ". . . .\n. . . .\n. . . 1", 1),
        find(MIXED, Cell(0, 9), ". . . .\n. . . .\n. . . .", 0),
    ]


def is_removable_checks(rules):
    return [
        check("is_removable([a])", lambda: rules.is_removable([a]), "False"),
        check("is_removable([a, c])", lambda: rules.is_removable([a, c]), "True"),
        check("is_removable([])", lambda: rules.is_removable([]), "False"),
    ]


def close_gaps_checks(rules):
    gaps = board_from("""
1 . 2 .
0 . 1 .
""")
    return [
        check("close_gaps(board)", lambda: rules.close_gaps(gaps), "1 2\n0 1", draw, on_board(gaps)),
        check("close_gaps(board)", lambda: rules.close_gaps(SMALL), draw(SMALL), draw, on_board(SMALL)),
    ]


def count_tiles_checks(rules):
    return [
        check("count_tiles(board)", lambda: rules.count_tiles(SMALL), "5", repr, on_board(SMALL)),
        check("count_tiles(board)", lambda: rules.count_tiles(MIXED), "12", repr, on_board(MIXED)),
        check("count_tiles([])", lambda: rules.count_tiles([]), "0"),
    ]


def group_score_checks(rules):
    return [check(f"group_score({size})", lambda size=size: rules.group_score(size), str(points)) for size, points in [(3, 1), (2, 0), (5, 9), (12, 100)]]


def has_moves_checks(rules):
    def on(drawing, expected):
        board = board_from(drawing)
        return check("has_moves(board)", lambda: rules.has_moves(board), expected, repr, on_board(board))

    return [
        on("0 1 0\n1 0 1", "False"),
        on("0 1 2\n1 2 2", "True"),
        on("0 1 2\n1 0 2", "True"),
        check("has_moves([])", lambda: rules.has_moves([]), "False"),
    ]


def clamp_cell_checks(rules):
    def clamp(cell, expected):
        return check(f"clamp_cell(board, {cell!r})", lambda: rules.clamp_cell(SMALL, cell), repr(expected), repr, on_board(SMALL))

    return [
        clamp(Cell(2, 1), Cell(2, 1)),
        clamp(Cell(3, 0), Cell(2, 0)),
        clamp(Cell(1, 5), Cell(1, 0)),
        clamp(Cell(-1, -1), Cell(0, 0)),
        check("clamp_cell([], Cell(3, 3))", lambda: rules.clamp_cell([], Cell(3, 3)), repr(Cell(0, 0))),
    ]


def undo_checks(rules):
    def after_undo():
        rules.undo(PLAYED)
        return PLAYED

    return [
        check("undo(state), where the scores were 0, 4 and 13", lambda: rules.undo(PLAYED), "past scores: 0\npresent score: 4\nbest score: 99", describe_state),
        check("undo(undo(state))", lambda: rules.undo(rules.undo(PLAYED)), "past scores: none\npresent score: 0\nbest score: 99", describe_state),
        check("undo(state), where past is empty", lambda: rules.undo(FRESH) is FRESH, "the same state", lambda same: "the same state" if same else "a different state"),
        check("state after undo(state)", after_undo, "past scores: 0, 4\npresent score: 13\nbest score: 99", describe_state),
    ]


STEPS = [
    Step("random_color", "step01_random_color.py", "Give every tile a random color.",
         "Multiply random() by the number of colors, then round down with int().",
         "The board is full of colors. Press New game for another one.", random_color_checks),
    Step("tile_at", "step02_tile_at.py", "Find the tile at a column and row.",
         "First check 0 <= col < len(board). Only then is board[col] a real column, and you can check 0 <= row < len(board[col]).",
         "Move the mouse over the board: the tile under it lights up.", tile_at_checks),
    Step("remove_from_column", "step03_remove_from_column.py", "Take tiles out of a column.",
         "A list comprehension makes a new list: [tile for tile in column if ...]. The test 'tile not in tiles' tells you whether a tile stays.",
         "Click some tiles: they disappear, and the ones above fall down.", remove_from_column_checks),
    Step("neighbors_of", "step04_neighbors_of.py", "List the four cells around a cell.",
         "The cell on the left is Cell(col - 1, row). Return a list with that one and three more like it.",
         "Move the mouse over the board: a plus lights up. Click to blast it away! The text under the board still thinks it's all one color. You'll fix that next.",
         neighbors_of_checks),
    Step("matching_neighbors", "step05_matching_neighbors.py", "Keep only the neighbors of the same color.",
         "Get the tile at cell first. If it's None, return []. Otherwise keep each neighbor whose tile is not None and has the same color.",
         "Move the mouse over the board: now only neighbors of the same color light up, but never further than one step away.",
         matching_neighbors_checks),
    Step("group_at", "step06_group_at.py", "Follow the matching neighbors until you have the whole group.",
         "Inside visit, tile = tile_at(board, cell) looks up the tile, and 'for neighbor in matching_neighbors(board, cell): visit(neighbor)' visits all the matching neighbors.",
         "Whole groups light up, however they twist and turn. Click a big one. This is SameGame!", group_at_checks),
    Step("is_removable", "step07_is_removable.py", "Allow only groups of two or more tiles.", "One character is enough.",
         "Single tiles no longer light up, and clicking them does nothing.", is_removable_checks),
    Step("close_gaps", "step08_close_gaps.py", "Take the empty columns off the board.",
         "A list comprehension again, this time over the board. A column is empty when its len() is 0.",
         "Clear a whole column: the rest slides over to fill the gap. It's quickest with 3 colors.", close_gaps_checks),
    Step("count_tiles", "step09_count_tiles.py", "Count the tiles that are left.",
         "Add up len(column) for every column in a loop, or use sum() with a generator.",
         "The Tiles number at the top counts down as you play.", count_tiles_checks),
    Step("group_score", "step10_group_score.py", "Give points for a group.",
         "In Python, x ** 2 is x times x. Don't forget the parentheses around size - 2, and a group smaller than 2 scores 0.",
         "You can score now! The text under the board shows what a group is worth before you click it.", group_score_checks),
    Step("has_moves", "step11_has_moves.py", "Find out whether the game is over.",
         "Loop over every column with enumerate(board), and over every row in it. As soon as matching_neighbors(board, Cell(col, row)) isn't empty, return True. After the loops, return False.",
         "Play until no groups are left. The game tells you it's over and remembers your best score.", has_moves_checks),
    Step("clamp_cell", "step12_clamp_cell.py", "Keep the keyboard cursor on the tiles.",
         "max(0, min(value, highest)) keeps a value between 0 and highest. The highest column is len(board) - 1. Check for an empty board before you look up a column.",
         "Click the board once, then play with the arrow keys and Enter. No mouse needed.", clamp_cell_checks),
    Step("undo", "step13_undo.py", "Go back one turn.",
         "state.past[-1] is the last turn in past, and state.past[:-1] is the rest. replace(state, past=..., present=...) makes a copy of state with those two changed.",
         "Remove a few groups, then press Undo: the tiles come flying back.", undo_checks),
]
