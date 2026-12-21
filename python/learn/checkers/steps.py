"""The steps of Checkers, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.checkers.drawing import board_from, copy_board, draw, move_marks
from games.checkers.model import Cell, Direction, Move, Piece
from games.shared.checks import Step, check


def on_board(board, extra: list[tuple[str, str]] = ()) -> list[tuple[str, str]]:
    """Shows the board a check is about."""
    return [("board", draw(board)), *extra]


def describe_cell(cell) -> str:
    """A cell the way Python writes it, also when it came back as a plain tuple."""
    if isinstance(cell, tuple) and len(cell) == 2:
        return repr(Cell(*cell))
    return repr(cell)


def describe_piece(square) -> str:
    """A piece the way Python writes it, also when it came back as a plain tuple."""
    if isinstance(square, tuple) and len(square) == 2:
        return repr(Piece(*square))
    return repr(square)


def describe_directions(directions) -> str:
    """One direction per line, sorted, because their order doesn't matter."""
    if not isinstance(directions, (list, tuple)):
        return repr(directions)
    if len(directions) == 0:
        return "an empty list"
    lines = [repr(Direction(*each)) if isinstance(each, tuple) and len(each) == 2 else repr(each) for each in directions]
    return "\n".join(sorted(lines))


def describe_move(move) -> str:
    """A move, one part per line, so it fits the narrow panel."""
    if not (isinstance(move, tuple) and len(move) == 3):
        return repr(move)
    from_, to, captured = (describe_cell(part) for part in move)
    return f"Move(from_={from_},\n     to={to},\n     captured={captured})"


def describe_moves_on(board):
    """The moves drawn on the board, and how many the list has."""

    def describe(moves) -> str:
        if not isinstance(moves, (list, tuple)):
            return repr(moves)
        noun = "move" if len(moves) == 1 else "moves"
        return f"{draw(board, move_marks(moves))}\n({len(moves)} {noun} in the list)"

    return describe


def describe_move_on(board):
    """One move drawn on the board, and its parts."""

    def describe(move) -> str:
        if not (isinstance(move, tuple) and len(move) == 3):
            return repr(move)
        return f"{draw(board, move_marks([move]))}\n{describe_move(move)}"

    return describe


def describe_counts(counts) -> str:
    if isinstance(counts, dict):
        return "{" + f"'yellow': {counts.get('yellow')!r}, 'blue': {counts.get('blue')!r}" + "}"
    return repr(counts)


def at(col: int, row: int) -> Cell:
    return Cell(col, row)


def step(from_: Cell, to: Cell) -> Move:
    return Move(from_, to, None)


def jump(from_: Cell, to: Cell, captured: Cell) -> Move:
    return Move(from_, to, captured)


START = board_from("""
. b . b . b . b
b . b . b . b .
. b . b . b . b
. . . . . . . .
. . . . . . . .
y . y . y . y .
. y . y . y . y
y . y . y . y .
""")

#: A few pieces and kings, for looking things up.
SCATTERED = board_from("""
. b . . . . . .
. . . . . . . .
. . . y . B . .
. . . . b . . .
. . . . . y . .
y . . . . . . .
. . . . . . . y
Y . . . . . . .
""")

#: Pieces with room to move, and pieces in the way.
CROWDED = board_from("""
. . . . . . . .
. . . . . . . .
. . . b . b . .
. . Y . . . . .
. . . . . . . .
y . . . y . . .
. y . . . . . .
. . y . . . . .
""")

#: Plain pieces that can jump, or almost.
JUMPY = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . b . b . . .
. . . y . . . .
b . b . y . b .
. y . . . y . .
. . . . . . . .
""")

#: A blue piece and a blue king among yellow pieces.
KINGS = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . y . . . y .
. . . b . B . .
. . y . y . . .
. . . . . . . .
. . . . . . . .
""")

#: Each player has pieces that can jump, and others that can't.
MUST_JUMP = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . b . . . b
. . y . . . y .
. . . . . . . .
. . . . . . . .
""")

#: Blue has no pieces left.
ONLY_YELLOW = board_from("""
. . . . . . . .
. . . . . . . .
. . . Y . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . y
. . . . y . . .
""")

#: The yellow piece is stuck: blue pieces block both ways.
STUCK = board_from("""
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . b . . .
. . . . . b . b
. . . . . . y .
""")

#: Blue can be jumped on Cell(col=2, row=3), but not on Cell(col=0, row=3).
CAREFUL = board_from("""
. . . . . . . .
. . . . . . . .
. b . . . . . .
. . . . . . . .
. . . y . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

#: Blue must jump. One jump is answered by the yellow king, the other isn't.
TRADE = board_from("""
. . . . . . . .
. . . . . . . .
. . . b . . . .
. . y . y . Y .
. . . . . . . .
. . . . . . . .
. . . . . . . .
. . . . . . . .
""")

EMPTY = board_from("\n".join([". . . . . . . ."] * 8))


def is_dark_square_checks(rules):
    cases = [(at(1, 0), True), (at(0, 0), False), (at(0, 7), True), (at(8, 1), False), (at(-1, 2), False)]
    return [check(f"is_dark_square({cell!r})", lambda cell=cell: rules.is_dark_square(cell), repr(expected)) for cell, expected in cases]


def start_board_checks(rules):
    def square(row: int, col: int):
        board = rules.start_board()
        return board[row][col]

    return [
        check("start_board()", lambda: draw(rules.start_board()), draw(START), str),
        check("start_board()[0][1]", lambda: square(0, 1), describe_piece(START[0][1]), describe_piece),
        check("start_board()[7][0]", lambda: square(7, 0), describe_piece(START[7][0]), describe_piece),
        check("start_board()[5][1], a light square", lambda: square(5, 1), "None", describe_piece),
    ]


def piece_at_checks(rules):
    def find(cell: Cell, expected):
        return check(
            f"piece_at(board, {cell!r})",
            lambda: rules.piece_at(copy_board(SCATTERED), cell),
            describe_piece(expected),
            describe_piece,
            on_board(SCATTERED),
        )

    return [
        find(at(1, 0), SCATTERED[0][1]),
        find(at(0, 7), SCATTERED[7][0]),
        find(at(2, 3), None),
        find(at(8, 3), None),
        find(at(2, -1), None),
        # In Python, board[6][-1] is the last square of row 6, not an error.
        find(at(-1, 6), None),
    ]


def forward_directions_checks(rules):
    up = [Direction(-1, -1), Direction(1, -1)]
    down = [Direction(-1, 1), Direction(1, 1)]
    cases = [
        (Piece("yellow", False), up),
        (Piece("blue", False), down),
        (Piece("yellow", True), up + down),
        (Piece("blue", True), up + down),
    ]
    return [
        check(
            f"forward_directions({piece!r})",
            lambda piece=piece: rules.forward_directions(piece),
            describe_directions(expected),
            describe_directions,
        )
        for piece, expected in cases
    ]


def simple_moves_checks(rules):
    def find(cell: Cell, expected: list[Move]):
        describe = describe_moves_on(CROWDED)
        return check(
            f"simple_moves(board, {cell!r})",
            lambda: rules.simple_moves(copy_board(CROWDED), cell),
            describe(expected),
            describe,
            on_board(CROWDED),
        )

    return [
        find(at(4, 5), [step(at(4, 5), at(3, 4)), step(at(4, 5), at(5, 4))]),
        find(at(0, 5), [step(at(0, 5), at(1, 4))]),
        find(at(2, 7), [step(at(2, 7), at(3, 6))]),
        find(at(5, 2), [step(at(5, 2), at(4, 3)), step(at(5, 2), at(6, 3))]),
        find(at(2, 3), [step(at(2, 3), at(1, 2)), step(at(2, 3), at(1, 4)), step(at(2, 3), at(3, 4))]),
    ]


def jumps_from_checks(rules):
    def find(board, cell: Cell, expected: list[Move]):
        describe = describe_moves_on(board)
        return check(
            f"jumps_from(board, {cell!r})",
            lambda: rules.jumps_from(copy_board(board), cell),
            describe(expected),
            describe,
            on_board(board),
        )

    return [
        find(JUMPY, at(3, 4), [jump(at(3, 4), at(1, 2), at(2, 3)), jump(at(3, 4), at(5, 2), at(4, 3))]),
        find(JUMPY, at(1, 6), []),
        find(JUMPY, at(5, 6), [jump(at(5, 6), at(7, 4), at(6, 5))]),
        find(KINGS, at(3, 4), [jump(at(3, 4), at(1, 6), at(2, 5)), jump(at(3, 4), at(5, 6), at(4, 5))]),
        find(KINGS, at(5, 4), [jump(at(5, 4), at(7, 2), at(6, 3)), jump(at(5, 4), at(3, 6), at(4, 5))]),
    ]


def apply_move_checks(rules):
    def make(drawing: str, move: Move, expected: str):
        board = board_from(drawing)
        return check(
            "apply_move(board, move)",
            lambda: rules.apply_move(copy_board(board), move),
            expected,
            draw,
            on_board(board, [("move", describe_move(move))]),
        )

    taking = board_from("""
    . . . .
    . . . .
    . b . .
    y . . .
    """)
    taken = jump(at(0, 3), at(2, 1), at(1, 2))

    def unchanged():
        board = copy_board(taking)
        rules.apply_move(board, taken)
        return board

    return [
        make(
            """
            . . . .
            . . . .
            . b . .
            y . . .
            """,
            taken,
            ". . . .\n. . y .\n. . . .\n. . . .",
        ),
        make(
            """
            . . . .
            . . y .
            . . . .
            . . . .
            """,
            step(at(2, 1), at(3, 0)),
            ". . . Y\n. . . .\n. . . .\n. . . .",
        ),
        make(
            """
            . . . .
            . . . .
            . . . .
            . . . .
            . . . .
            . . . .
            . b . .
            . . . .
            """,
            step(at(1, 6), at(0, 7)),
            ". . . .\n. . . .\n. . . .\n. . . .\n. . . .\n. . . .\n. . . .\nB . . .",
        ),
        make(
            """
            . Y . .
            . . . .
            . . . .
            . . . .
            """,
            step(at(1, 0), at(0, 1)),
            ". . . .\nY . . .\n. . . .\n. . . .",
        ),
        check(
            "board after apply_move(board, move)",
            unchanged,
            draw(taking),
            draw,
            on_board(taking, [("move", describe_move(taken))]),
        ),
    ]


def legal_moves_checks(rules):
    def find(board, player: str, expected: list[Move]):
        describe = describe_moves_on(board)
        return check(
            f"legal_moves(board, {player!r})",
            lambda: rules.legal_moves(copy_board(board), player),
            describe(expected),
            describe,
            on_board(board),
        )

    return [
        find(
            START,
            "yellow",
            [
                step(at(0, 5), at(1, 4)),
                step(at(2, 5), at(1, 4)),
                step(at(2, 5), at(3, 4)),
                step(at(4, 5), at(3, 4)),
                step(at(4, 5), at(5, 4)),
                step(at(6, 5), at(5, 4)),
                step(at(6, 5), at(7, 4)),
            ],
        ),
        find(MUST_JUMP, "yellow", [jump(at(2, 5), at(4, 3), at(3, 4))]),
        find(MUST_JUMP, "blue", [jump(at(3, 4), at(1, 6), at(2, 5)), jump(at(7, 4), at(5, 6), at(6, 5))]),
        find(ONLY_YELLOW, "blue", []),
    ]


def winner_checks(rules):
    def find(board, player: str, expected):
        return check(f"winner(board, {player!r})", lambda: rules.winner(copy_board(board), player), repr(expected), repr, on_board(board))

    return [
        find(START, "yellow", None),
        find(ONLY_YELLOW, "blue", "yellow"),
        find(STUCK, "yellow", "blue"),
        find(STUCK, "blue", None),
    ]


def count_pieces_checks(rules):
    def count(board, yellow: int, blue: int):
        return check(
            "count_pieces(board)",
            lambda: rules.count_pieces(copy_board(board)),
            describe_counts({"yellow": yellow, "blue": blue}),
            describe_counts,
            on_board(board),
        )

    return [count(START, 12, 12), count(SCATTERED, 5, 3), count(EMPTY, 0, 0)]


def choose_move_checks(rules):
    def choose(board, value: float, expected: Move | None):
        describe = describe_move_on(board)
        return check(
            f"choose_move(board, 'blue', lambda: {value})",
            lambda: rules.choose_move(copy_board(board), "blue", lambda: value),
            describe(expected),
            describe,
            on_board(board),
        )

    safe = step(at(1, 2), at(0, 3))
    free = jump(at(3, 2), at(1, 4), at(2, 3))
    return [
        choose(CAREFUL, 0, safe),
        choose(CAREFUL, 0.99, safe),
        choose(TRADE, 0, free),
        choose(TRADE, 0.99, free),
        choose(ONLY_YELLOW, 0.5, None),
    ]


STEPS = [
    Step(
        "is_dark_square",
        "step01_is_dark_square.py",
        "Tell the dark squares from the light ones.",
        "cell.col + cell.row is odd on every dark square, and x % 2 is the remainder when you divide x by 2: "
        "1 for odd numbers. The cell is on the board when 0 <= cell.col < SIZE, and the same for cell.row. "
        "Join the tests with and.",
        "The board turns into a checkerboard. The pieces come next: they go on the dark squares.",
        is_dark_square_checks,
    ),
    Step(
        "start_board",
        "step02_start_board.py",
        "Put twelve pieces of each player on the board.",
        "Inside the inner loop: if not is_dark_square(Cell(col, row)), the square stays empty. Else, if row < 3, "
        "append Piece(player='blue', is_king=False), and if row >= 5, a yellow one. if, elif and else pick "
        "exactly one of them.",
        "Twelve pieces each appear: solid yellow ones at the bottom, blue rings at the top. You can’t pick any "
        "of them up yet.",
        start_board_checks,
    ),
    Step(
        "piece_at",
        "step03_piece_at.py",
        "Find out what stands on a square.",
        "board[row] is a row, and board[row][col] a square. First check 0 <= cell.row < len(board), and then "
        "0 <= cell.col < len(board[cell.row]). Only when both are True, return board[cell.row][cell.col]. "
        "Otherwise return None.",
        "Click one of your yellow pieces: it lifts up, ringed in white. It can’t go anywhere yet. With the "
        "keyboard: move with the arrow keys and press Enter.",
        piece_at_checks,
    ),
    Step(
        "forward_directions",
        "step04_forward_directions.py",
        "List the directions in which a piece may move.",
        "If piece.is_king, return all four directions. Otherwise, piece.player == 'yellow' tells you whether "
        "the piece goes up (row=-1) or down (row=1).",
        "Pick up one of your pieces: two small arrows point the way it may go. A king will get four.",
        forward_directions_checks,
    ),
    Step(
        "simple_moves",
        "step05_simple_moves.py",
        "List the moves of a piece without a jump.",
        "for direction in forward_directions(piece): goes through the directions. Inside, "
        "moves.append(Move(from_=cell, to=to, captured=None)) adds a move, once you have checked "
        "is_dark_square(to) and piece_at(board, to) is None.",
        "Pick up a piece: green rings mark where it can go. Click one, or drag the piece there. The computer "
        "moves too. Nobody can jump yet, so sooner or later the pieces get stuck.",
        simple_moves_checks,
    ),
    Step(
        "jumps_from",
        "step06_jumps_from.py",
        "List the jumps of a piece.",
        "In each direction, over is Cell(col=cell.col + direction.col, row=cell.row + direction.row), and to "
        "is twice as far. piece_at(board, over) is the piece on over, or None: check that it isn't None "
        "before you look at its .player.",
        "Move a piece next to one of the other player’s, with an empty square behind it, and jump! The piece "
        "you jump over stays on the board for now: the next step takes it off. Jumping isn’t a must yet either.",
        jumps_from_checks,
    ),
    Step(
        "apply_move",
        "step07_apply_move.py",
        "Take jumped pieces off the board, and crown kings.",
        "if captured is not None: after[captured.row][captured.col] = None. For the crown: the far row is 0 "
        "when piece.player is 'yellow', and SIZE - 1 when it's 'blue'.",
        "Jump a piece: now it comes off the board. Get a piece to the far row: it’s crowned king, with a crown "
        "on top, and can move and jump backwards too.",
        apply_move_checks,
    ),
    Step(
        "legal_moves",
        "step08_legal_moves.py",
        "Allow only jumps when a piece can jump.",
        "Collect the jumps in a list of their own: jumps = []. After the loops, if jumps: is true when there "
        "are any.",
        "When you can jump, only the pieces that can jump wear a ring, and the text under the board says you "
        "must. Leave a piece where the computer can jump it: it will.",
        legal_moves_checks,
    ),
    Step(
        "winner",
        "step09_winner.py",
        "Find out whether the player to move has lost.",
        "len(legal_moves(board, player)) tells you how many moves player has. The other player is "
        "'blue' if player == 'yellow' else 'yellow'.",
        "Play a game to the end: when a player can’t move, the game says who won. Choose 2 under Players to "
        "play against a friend.",
        winner_checks,
    ),
    Step(
        "count_pieces",
        "step10_count_pieces.py",
        "Count the pieces of each player.",
        "Start with counts = {'yellow': 0, 'blue': 0}. Loop over every row, and over every square in it. For "
        "a piece, counts[square.player] += 1 counts one more for its player.",
        "The numbers at the top count each player’s pieces. Watch them drop as pieces are taken.",
        count_pieces_checks,
    ),
    Step(
        "choose_move",
        "step11_choose_move.py",
        "Pick the move that is best after the other player’s answer.",
        "Inside the loop over the replies: counts = count_pieces(apply_move(after, reply)), and the count for "
        "player is counts[player] - counts[other]. min(score, count) is the lower of the two.",
        "Choose 1 player and Medium. The computer no longer walks into your jumps, and it jumps where you can’t "
        "jump back. Can you still beat it?",
        choose_move_checks,
    ),
]
