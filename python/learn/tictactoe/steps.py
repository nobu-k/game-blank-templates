"""The steps of Tic-Tac-Toe, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.tictactoe.drawing import board_from, draw

EMPTY = ". . . / . . . / . . ."
CENTER = ". . . / . X . / . . ."
OPENING = "X . . / . O . / . . X"
MIXED = "X . O / . X . / O . ."
X_TOP = "X X X / O O . / . . ."
O_DIAGONAL = "O X X / . O . / X . O"
O_COLUMN = "X . O / X . O / . X O"
FULL = "X O X / X O O / O X X"
ALMOST_FULL = "X O X / X O O / O X ."
TWO_PAIRS = "X X . / O O . / . . ."
BLOCKED = "X X O / . O . / . . ."
FORK = "X . X / . O . / O . X"


def on_board(drawing: str, turn: str | None = None) -> list[tuple[str, str]]:
    """Shows the board a check is about, and whose turn it is there."""
    context = [("board", draw(board_from(drawing)))]
    if turn:
        context.append(("whose turn", repr(turn)))
    return context


def describe_squares(squares) -> str:
    """Sorted, because their order doesn't matter."""
    return repr(sorted(squares))


def place_mark_checks(rules):
    def unchanged():
        board = board_from(CENTER)
        rules.place_mark(board, 0, "O")
        return board

    return [
        check("place_mark(board, 4, 'X')", lambda: rules.place_mark(board_from(EMPTY), 4, "X"), draw(board_from(CENTER)), draw, on_board(EMPTY)),
        check("place_mark(board, 8, 'O')", lambda: rules.place_mark(board_from(CENTER), 8, "O"), ". . .\n. X .\n. . O", draw, on_board(CENTER)),
        check("place_mark(board, 4, 'O'), where square 4 is taken", lambda: rules.place_mark(board_from(CENTER), 4, "O"), draw(board_from(CENTER)), draw, on_board(CENTER)),
        check("board after place_mark(board, 0, 'O')", unchanged, draw(board_from(CENTER)), draw, on_board(CENTER)),
    ]


def next_mark_checks(rules):
    cases = [(EMPTY, "X"), (CENTER, "O"), ("X . . / . O . / . . .", "X"), (OPENING, "O")]
    return [
        check("next_mark(board)", lambda drawing=drawing: rules.next_mark(board_from(drawing)), repr(expected), repr, on_board(drawing))
        for drawing, expected in cases
    ]


def empty_squares_checks(rules):
    cases = [(EMPTY, "[0, 1, 2, 3, 4, 5, 6, 7, 8]"), (MIXED, "[1, 3, 5, 7, 8]"), (FULL, "[]")]
    return [
        check("empty_squares(board)", lambda drawing=drawing: rules.empty_squares(board_from(drawing)), expected, describe_squares, on_board(drawing))
        for drawing, expected in cases
    ]


def three_in_a_row_checks(rules):
    def on(drawing, line, expected):
        return check(f"three_in_a_row(board, {line!r})", lambda: rules.three_in_a_row(board_from(drawing), line), repr(expected), repr, on_board(drawing))

    return [
        on(X_TOP, (0, 1, 2), True),
        on(X_TOP, (3, 4, 5), False),
        on(O_DIAGONAL, (0, 4, 8), True),
        on(O_DIAGONAL, (2, 4, 6), False),
        on(EMPTY, (0, 1, 2), False),
    ]


def winner_checks(rules):
    cases = [(X_TOP, "X"), (O_COLUMN, "O"), (O_DIAGONAL, "O"), (FULL, None), (EMPTY, None)]
    return [
        check("winner(board)", lambda drawing=drawing: rules.winner(board_from(drawing)), repr(expected), repr, on_board(drawing))
        for drawing, expected in cases
    ]


def is_full_checks(rules):
    cases = [(EMPTY, False), (FULL, True), (ALMOST_FULL, False)]
    return [
        check("is_full(board)", lambda drawing=drawing: rules.is_full(board_from(drawing)), repr(expected), repr, on_board(drawing))
        for drawing, expected in cases
    ]


def winning_move_checks(rules):
    def find(drawing, mark, expected):
        return check(f"winning_move(board, {mark!r})", lambda: rules.winning_move(board_from(drawing), mark), repr(expected), repr, on_board(drawing))

    return [
        find(TWO_PAIRS, "X", 2),
        find(TWO_PAIRS, "O", 5),
        find(BLOCKED, "O", 6),
        find(BLOCKED, "X", None),
        find(EMPTY, "X", None),
    ]


def minimax_checks(rules):
    def value(drawing, mark, expected, turn=None):
        return check(f"minimax(board, {mark!r})", lambda: rules.minimax(board_from(drawing), mark), repr(expected), repr, on_board(drawing, turn))

    return [
        value(X_TOP, "X", 1),
        value(FULL, "O", 0),
        value(TWO_PAIRS, "X", 1, "X"),
        value(FORK, "O", -1, "O"),
        value(OPENING, "O", 0, "O"),
    ]


STEPS = [
    Step("place_mark", "step01_place_mark.py", "Put a mark on an empty square.",
         "list(board) makes a copy of the board. Put the mark into the copy with copy[square] = mark, and return the copy. Before that, check whether board[square] is None.",
         "Click a square or press a key from 1 to 9: an X appears. They're all X's for now.", place_mark_checks),
    Step("next_mark", "step02_next_mark.py", "Find out whose turn it is.",
         "board.count('X') counts the X's in the list, and board.count('O') the O's.",
         "X and O take turns now. Choose 2 players and play both sides: the computer can't find a free square yet. Click a taken square too: nothing happens.",
         next_mark_checks),
    Step("empty_squares", "step03_empty_squares.py", "List the numbers of the empty squares.",
         "for square, mark in enumerate(board): goes over the squares, with the number and the mark of each. Make an empty list first, and append the numbers of the empty squares to it.",
         "Choose 1 player: the computer answers each move with an O on a random free square. Nobody wins yet, not even with three in a row.",
         empty_squares_checks),
    Step("three_in_a_row", "step04_three_in_a_row.py", "Tell whether a line has three of the same mark.",
         "a, b, c = line gives the three numbers names. Then check that board[a] is not None, compare board[a], board[b] and board[c] with ==, and join the tests with and.",
         "Get three in a row: the line lights up. The game still goes on, though.", three_in_a_row_checks),
    Step("winner", "step05_winner.py", "Find the mark with three in a row, if there is one.",
         "Loop over the lines with for line in LINES. As soon as three_in_a_row(board, line) is True, return the mark on one of its squares, such as board[line[0]]. After the loop, return None.",
         "Win a game: it ends, says who won and how, and counts it at the top. Try to lose one too.", winner_checks),
    Step("is_full", "step06_is_full.py", "Tell whether every square has a mark.",
         "You already have a function that lists the empty squares. How long is that list when the board is full? len() tells you.",
         "Fill the board without three in a row: the game ends in a draw, and the Draws number counts it.", is_full_checks),
    Step("winning_move", "step07_winning_move.py", "Find a square that wins at once.",
         "for square in empty_squares(board): loops over the free squares. place_mark(board, square, mark) makes the board after that move and leaves board as it is, so you can try them all.",
         "Choose Medium: the computer takes a win when it has one, and blocks yours. Can you still beat it? Hint: make two threats at once.",
         winning_move_checks),
    Step("minimax", "step08_minimax.py", "Work out how the game ends if both players play perfectly.",
         "A list comprehension can collect the results: [minimax(...) for square in empty_squares(board)]. max(results) and min(results) give the highest and the lowest. If max() says its argument is empty, the board was full: check point 2. A RecursionError means the function never stops calling itself.",
         "Choose Hard and try to beat it. You can't: a draw is the best you can get.", minimax_checks),
]
