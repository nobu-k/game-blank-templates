"""The steps of Doubles, in order, with the checks that tell when each one works."""

from __future__ import annotations

from dataclasses import replace

from games.doubles.drawing import board_from, draw, is_board
from games.doubles.model import Cell, GameState, MergedRow, Moved, Turn
from games.shared.checks import Step, check


def show_board(board):
    return [("board (. is an empty square)", draw(board))]


def copy(board):
    """A fresh copy for each call, so a function that changes its board can't spoil the next check."""
    return [list(row) for row in board]


def describe_cells(cells) -> str:
    """One square per line, in the order of the list, because the order matters."""
    if not isinstance(cells, list):
        return repr(cells)
    return "\n".join(repr(cell) for cell in cells) if cells else "an empty list"


def describe_merged(result) -> str:
    if isinstance(result, MergedRow):
        return f"row: {result.row!r}\npoints: {result.points!r}"
    if isinstance(result, (list, tuple)):
        return f"a {type(result).__name__}, not a MergedRow: {result!r}"
    return repr(result)


def merged(row, points) -> str:
    return describe_merged(MergedRow(row, points))


def describe_moved(result) -> str:
    if isinstance(result, Moved):
        return f"{draw(result.board)}\npoints: {result.points!r}"
    if isinstance(result, list) and is_board(result):
        return f"a board, not a Moved:\n{draw(result)}"
    if isinstance(result, (list, tuple)):
        return f"a {type(result).__name__}, not a Moved: {result!r}"
    return repr(result)


def moved(drawing: str, points: int) -> str:
    return describe_moved(Moved(board_from(drawing), points))


def drawn(drawing: str) -> str:
    """The same board, drawn, when nothing should change it."""
    return draw(board_from(drawing))


SCATTERED = board_from("""
2 .  . 4
. 4  . .
8 .  2 .
. .  . 16
""")

STUCK = board_from("""
2 4 2 4
4 2 4 2
2 4 2 4
4 2 4 2
""")

TO_MOVE = board_from("""
2 . 2 .
. 4 . 4
2 2 . .
. . . 2
""")

NUMBERED = board_from("""
 1  2  3  4
 5  6  7  8
 9 10 11 12
13 14 15 16
""")


def turn(score: int) -> Turn:
    return Turn(SCATTERED, score, "left", None)


PLAYED = GameState(best=120, best_before=100, previous=turn(20), present=turn(28), keep_going=False, blocked=None, undone=False, round=0)
FRESH = replace(PLAYED, previous=None, present=turn(0))


def describe_turn(turn) -> str:
    return f"the turn with score {turn.score}" if isinstance(turn, Turn) else repr(turn)


def describe_state(state) -> str:
    if not isinstance(state, GameState):
        return repr(state)
    return f"present: {describe_turn(state.present)}\nprevious: {describe_turn(state.previous)}\nbest: {state.best!r}"


def empty_cells_checks(rules):
    def on(board, expected):
        return check("empty_cells(board)", lambda: rules.empty_cells(copy(board)), describe_cells(expected), describe_cells, show_board(board))

    return [
        on(board_from(". 2 . .\n4 8 2 4\n2 . 16 .\n4 2 8 2"), [Cell(0, 0), Cell(0, 2), Cell(0, 3), Cell(2, 1), Cell(2, 3)]),
        on(board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 ."), [Cell(3, 3)]),
        on(STUCK, []),
    ]


def add_random_tile_checks(rules):
    def add(random, expected):
        return check(
            f"add_random_tile(board, lambda: {random})",
            lambda: rules.add_random_tile(copy(SCATTERED), lambda: random),
            drawn(expected),
            draw,
            show_board(SCATTERED),
        )

    def unchanged():
        board = copy(SCATTERED)
        rules.add_random_tile(board, lambda: 0.99)
        return board

    return [
        add(0, "2 2 . 4\n. 4 . .\n8 . 2 .\n. . . 16"),
        add(0.99, "2 . . 4\n. 4 . .\n8 . 2 .\n. . 4 16"),
        add(0.5, "2 . . 4\n. 4 . .\n8 2 2 .\n. . . 16"),
        check("add_random_tile(board, lambda: 0), on a full board", lambda: rules.add_random_tile(copy(STUCK), lambda: 0), draw(STUCK), draw, show_board(STUCK)),
        check("board after add_random_tile(board, lambda: 0.99)", unchanged, draw(SCATTERED), draw),
    ]


def slide_row_checks(rules):
    def slide(row, expected):
        return check(f"slide_row({row!r})", lambda: rules.slide_row(list(row)), repr(expected))

    def unchanged():
        row = [0, 2, 0, 4]
        rules.slide_row(row)
        return row

    return [
        slide([0, 2, 0, 4], [2, 4, 0, 0]),
        slide([2, 0, 0, 2], [2, 2, 0, 0]),
        slide([0, 0, 0, 8], [8, 0, 0, 0]),
        slide([2, 4, 8, 16], [2, 4, 8, 16]),
        check("row after slide_row(row), where row is [0, 2, 0, 4]", unchanged, "[0, 2, 0, 4]"),
    ]


def merge_row_checks(rules):
    def merge(row, expected, points):
        return check(f"merge_row({row!r})", lambda: rules.merge_row(list(row)), merged(expected, points), describe_merged)

    def unchanged():
        row = [2, 2, 4, 0]
        rules.merge_row(row)
        return row

    return [
        merge([2, 2, 4, 0], [4, 4, 0, 0], 4),
        merge([2, 2, 2, 2], [4, 4, 0, 0], 8),
        merge([8, 8, 8, 0], [16, 8, 0, 0], 16),
        merge([2, 4, 2, 4], [2, 4, 2, 4], 0),
        check("row after merge_row(row), where row is [2, 2, 4, 0]", unchanged, "[2, 2, 4, 0]"),
    ]


def move_left_checks(rules):
    def move(drawing, expected, points):
        board = board_from(drawing)
        return check("move_left(board)", lambda: rules.move_left(copy(board)), moved(expected, points), describe_moved, show_board(board))

    def unchanged():
        board = copy(TO_MOVE)
        rules.move_left(board)
        return board

    return [
        move("2 2 . .\n4 . 4 .\n. . . 2\n8 4 2 .", "4 . . .\n8 . . .\n2 . . .\n8 4 2 .", 12),
        move("2 2 2 2\n. . . .\n16 16 . 4\n. . . .", "4 4 . .\n. . . .\n32 4 . .\n. . . .", 40),
        move(". 2 . 4\n. . . .\n4 . . 2\n. . . .", "2 4 . .\n. . . .\n4 2 . .\n. . . .", 0),
        check("board after move_left(board)", unchanged, draw(TO_MOVE), draw),
    ]


def rotate_checks(rules):
    def unchanged():
        board = copy(NUMBERED)
        rules.rotate(board)
        return board

    return [
        check("rotate(board)", lambda: rules.rotate(copy(NUMBERED)), drawn("13 9 5 1\n14 10 6 2\n15 11 7 3\n16 12 8 4"), draw, show_board(NUMBERED)),
        check("rotate(board)", lambda: rules.rotate(copy(SCATTERED)), drawn(". 8 . 2\n. . 4 .\n. 2 . .\n16 . . 4"), draw, show_board(SCATTERED)),
        check("rotate(rotate(rotate(rotate(board))))", lambda: rules.rotate(rules.rotate(rules.rotate(rules.rotate(copy(NUMBERED))))), draw(NUMBERED), draw, show_board(NUMBERED)),
        check("board after rotate(board)", unchanged, draw(NUMBERED), draw),
    ]


def move_checks(rules):
    def slide(direction, expected, points):
        return check(f'move(board, "{direction}")', lambda: rules.move(copy(TO_MOVE), direction), moved(expected, points), describe_moved, show_board(TO_MOVE))

    def unchanged():
        board = copy(TO_MOVE)
        rules.move(board, "up")
        return board

    return [
        slide("left", "4 . . .\n8 . . .\n4 . . .\n2 . . .", 16),
        slide("right", ". . . 4\n. . . 8\n. . . 4\n. . . 2", 16),
        slide("up", "4 4 2 4\n. 2 . 2\n. . . .\n. . . .", 4),
        slide("down", ". . . .\n. . . .\n. 4 . 4\n4 2 2 2", 4),
        check('board after move(board, "up")', unchanged, draw(TO_MOVE), draw),
    ]


def can_move_checks(rules):
    def on(note, board, expected):
        return check(f"can_move(board), {note}", lambda: rules.can_move(copy(board)), repr(expected), repr, show_board(board))

    return [
        on("a full board without pairs", STUCK, False),
        on("two 8s side by side", board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 8 8"), True),
        on("two 16s one above the other", board_from("2 4 2 16\n4 2 4 16\n2 4 2 4\n4 2 4 2"), True),
        on("one empty square", board_from("2 4 2 4\n4 2 4 2\n2 4 2 4\n4 2 4 ."), True),
    ]


def highest_tile_checks(rules):
    def on(board, expected):
        return check("highest_tile(board)", lambda: rules.highest_tile(copy(board)), repr(expected), repr, show_board(board))

    return [
        on(SCATTERED, 16),
        on(board_from("128 2 . .\n4 . . .\n. . . .\n. . . 2"), 128),
        on(board_from("2 4 2 4\n4 1024 4 2\n2 4 512 4\n4 2 4 2"), 1024),
        on(board_from(". . . .\n. . . .\n. . . .\n. . . ."), 0),
    ]


def undo_checks(rules):
    def after_undo():
        rules.undo(PLAYED)
        return PLAYED

    return [
        check("undo(state), where the score was 20 and is now 28", lambda: rules.undo(PLAYED), "present: the turn with score 20\nprevious: None\nbest: 120", describe_state),
        check("undo(undo(state))", lambda: rules.undo(rules.undo(PLAYED)), "present: the turn with score 20\nprevious: None\nbest: 120", describe_state),
        check("undo(state), where previous is None", lambda: rules.undo(FRESH) is FRESH, "the same state", lambda same: "the same state" if same else "a different state"),
        check("state after undo(state)", after_undo, "present: the turn with score 28\nprevious: the turn with score 20\nbest: 120", describe_state),
    ]


STEPS = [
    Step("empty_cells", "step01_empty_cells.py", "List the empty squares of the board.",
         "Use a loop inside a loop: for row in range(len(board)), and inside it for col in range(len(board[row])). Where board[row][col] == 0, cells.append(Cell(row, col)).",
         "Two 2s appear in the top left corner. New game puts them there again: the next step makes it random.",
         empty_cells_checks),
    Step("add_random_tile", "step02_add_random_tile.py", "Put a 2 or a 4 on a random empty square.",
         "cells[int(random() * len(cells))] is a random square from the list. 2 if random() < 0.9 else 4 is a 2 nine times in ten, and otherwise a 4.",
         "Press New game a few times: the two tiles land somewhere new each time, and now and then one is a 4. The arrows still do nothing.",
         add_random_tile_checks),
    Step("slide_row", "step03_slide_row.py", "Slide the tiles of a row to the left.",
         "[value for value in row if value != 0] makes a new list with only the tiles. Then add 0s to the end until it is as long as row: [0] * 3 is [0, 0, 0], and + puts two lists together.",
         "Press any arrow key: the tiles slide left, and a new tile appears. Every arrow goes left for now, so the tiles soon get stuck: press New game for more.",
         slide_row_checks),
    Step("merge_row", "step04_merge_row.py", "Merge equal neighbors into one tile worth double.",
         "In a for loop over index, the test is result[index] != 0 and result[index] == result[index + 1]. result[index] *= 2 doubles a number. Don't forget slide_row(result) at the end.",
         "Slide two equal tiles together: they become one, worth double. Every arrow still goes left, so press New game when nothing moves. Score stays at 0: that's the next step.",
         merge_row_checks),
    Step("move_left", "step05_move_left.py", "Move every row left and add up the points.",
         "Start with rows = [] and points = 0. In a for row in board loop, merged = merge_row(slide_row(row)); append merged.row to rows and add merged.points to points. Return Moved(rows, points).",
         "Merge some tiles: Score goes up by the number on every new tile, and Best keeps your highest score.",
         move_left_checks),
    Step("rotate", "step06_rotate.py", "Turn the board a quarter turn clockwise.",
         "Row i of the turned board is column i of the old one, read from the bottom up. [row[i] for row in board] is column i from the top down, and [row[i] for row in reversed(board)] is the same from the bottom up. Do it for every i in range(len(board)).",
         "Press the right arrow key: the tiles slide right. Behind the scenes, the board turns round, slides left and turns back. Up and down still go left.",
         rotate_checks),
    Step("move", "step07_move.py", "Make every arrow work: turn, move left, turn back.",
         'One quarter turn puts the bottom edge on the left, so down needs 1 turn and up needs 3. A dictionary can look them up: {"left": 0, "down": 1, "right": 2, "up": 3}[direction]. Start with turned = board, then for _ in range(turns): turned = rotate(turned). After move_left, turn its board 4 - turns more times.',
         "All four arrow keys work, and so do W A S D and dragging across the board with the mouse. This is Doubles! Make a 1024 if you can.",
         move_checks),
    Step("can_move", "step08_can_move.py", "Find out whether any move is left.",
         "return len(empty_cells(board)) > 0 or ... puts the tests together: or stops at the first one that is True.",
         "Play until the board is full and nothing can merge: the game tells you it's over, and New game starts another.",
         can_move_checks),
    Step("highest_tile", "step09_highest_tile.py", "Find the highest number on the board.",
         "Start with highest = 0, and loop over every number in every row, keeping the bigger one: max(a, b) is the bigger of a and b.",
         "The numbers above the board light up as far as your highest tile. Make a 1024 and the game congratulates you, then lets you keep going.",
         highest_tile_checks),
    Step("undo", "step10_undo.py", "Take back the last move.",
         "if state.previous is None: return state. Then replace(state, present=state.previous, previous=None) makes a copy of state with those two changed.",
         "Make a move, then press Undo, or U on the keyboard: the move and its new tile are gone. Press it again: only one move can be taken back.",
         undo_checks),
]
