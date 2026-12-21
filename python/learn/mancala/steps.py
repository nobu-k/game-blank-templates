"""The steps of Mancala, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.mancala.drawing import PIT_NUMBERS, board_from, draw_board, move_kind, pits_with_stones, play_out
from games.shared.checks import Step, check

NUMBERS = [("pit numbers", PIT_NUMBERS)]


def show_board(board, marked=None, label="board"):
    """The board a check is about, with one pit or store marked."""
    title = label if marked is None else f"{label} (pit {marked} is marked [ ])"
    return [(title, draw_board(board, marked))]


def describe_pits(pits) -> str:
    """A list of pits, in order, since the order doesn't matter."""
    if not isinstance(pits, (list, tuple)):
        return repr(pits)
    try:
        return repr(sorted(pits))
    except TypeError:
        return repr(list(pits))


def describe_sowing(result) -> str:
    if isinstance(result, (tuple, list)) and len(result) == 2:
        board, last = result
        return f"{draw_board(board, last)}\nlast: {last!r}"
    return f"{result!r}, which is not Sowing(board, last)"


def describe_choice(board, player):
    """What kind of pit the computer picked, since more than one may be right."""

    def describe(pit) -> str:
        if not isinstance(pit, int) or isinstance(pit, bool):
            return f"{pit!r}, which is not a number"
        if pit in pits_with_stones(board, player):
            kind = move_kind(board, pit, player)
            if kind == "again":
                return "a pit that gives another turn"
            if kind == "capture":
                return "a pit that captures"
            return "a pit that does neither"
        own = 0 <= pit <= 5 if player == "green" else 7 <= pit <= 12
        return f"{pit}, which is empty" if own else f"{pit}, which is not one of {player}'s pits"

    return describe


START = board_from("""
       4   4   4   4   4   4
   0                           0
       4   4   4   4   4   4
""")

# Purple's pit 11 and green's pit 5 hold enough stones to go round a corner
# and past the other player's store.
LONG = board_from("""
       1  10   0   2   3   1
   5                           6
       2   0   3   1   4   9
""")

# Pit 3 holds 13 stones: they go all the way round.
LAP = board_from("""
       2   1   0   3   1   2
   6                           7
       1   0   2  13   5   5
""")

SOWN = board_from("""
       2   0   5   3   1   4
   6                          10
       1   0   1   4   2   0
""")

GREEN_EMPTY = board_from("""
       3   0   2   5   1   0
  20                          17
       0   0   0   0   0   0
""")

PURPLE_EMPTY = board_from("""
       0   0   0   0   0   0
  15                          21
       2   0   1   0   4   5
""")

ONE_LEFT_EACH = board_from("""
       0   0   1   0   0   0
  22                          24
       0   0   0   0   0   1
""")

SWEPT = board_from("""
       0   0   0   0   0   0
  23                          25
       0   0   0   0   0   0
""")

# Pit 0 captures, pit 2 lands in the store, and pit 4 does neither.
CHOICES = board_from("""
       2   5   4   1   3   2
  12                          11
       1   0   4   0   3   0
""")

# Pit 0 captures; pits 3 and 5 do neither.
CAPTURE_ONLY = board_from("""
       3   6   2   4   1   2
  10                          11
       1   0   0   5   0   3
""")

# For purple: pit 7 captures, pit 10 lands in the store, pit 11 neither.
PURPLE_CHOICES = board_from("""
       0   5   3   0   0   2
   9                          11
       3   2   4   6   1   2
""")

NEITHER = board_from("""
       3   2   4   1   3   2
  10                          12
       0   0   0   2   4   5
""")


def pits_of_checks(rules):
    return [
        check("pits_of('green')", lambda: rules.pits_of("green"), "[0, 1, 2, 3, 4, 5]", describe_pits, NUMBERS),
        check("pits_of('purple')", lambda: rules.pits_of("purple"), "[7, 8, 9, 10, 11, 12]", describe_pits, NUMBERS),
    ]


def store_of_checks(rules):
    return [
        check("store_of('green')", lambda: rules.store_of("green"), "6", repr, NUMBERS),
        check("store_of('purple')", lambda: rules.store_of("purple"), "13", repr, NUMBERS),
    ]


def next_pit_checks(rules):
    def after(pit, player, expected):
        return check(f"next_pit({pit}, {player!r})", lambda: rules.next_pit(pit, player), repr(expected), repr, NUMBERS)

    return [after(3, "green", 4), after(5, "green", 6), after(5, "purple", 7), after(13, "purple", 0), after(12, "green", 0)]


def sow_checks(rules):
    def sow_from(board, pit, player):
        return check(
            f"sow(board, {pit}, {player!r})",
            lambda: rules.sow(list(board), pit, player),
            describe_sowing(play_out(board, pit, player)),
            describe_sowing,
            show_board(board, pit),
        )

    def unchanged():
        board = list(START)
        rules.sow(board, 2, "green")
        return board

    return [
        sow_from(START, 2, "green"),
        sow_from(LONG, 11, "purple"),
        sow_from(LONG, 5, "green"),
        sow_from(LAP, 3, "green"),
        check("board after sow(board, 2, 'green')", unchanged, draw_board(START), draw_board, show_board(START, 2)),
    ]


def is_extra_turn_checks(rules):
    def extra(last, player, expected):
        return check(f"is_extra_turn({last}, {player!r})", lambda: rules.is_extra_turn(last, player), repr(expected), repr, NUMBERS)

    return [extra(6, "green", True), extra(13, "purple", True), extra(13, "green", False), extra(6, "purple", False), extra(5, "green", False)]


def opposite_pit_checks(rules):
    return [
        check(f"opposite_pit({pit})", lambda pit=pit: rules.opposite_pit(pit), repr(expected), repr, NUMBERS)
        for pit, expected in [(0, 12), (4, 8), (12, 0), (9, 3)]
    ]


def capture_checks(rules):
    def after(last, player, expected):
        return check(
            f"capture(board, {last}, {player!r})",
            lambda: rules.capture(list(SOWN), last, player),
            draw_board(expected),
            draw_board,
            show_board(SOWN, last),
        )

    def unchanged():
        board = list(SOWN)
        rules.capture(board, 2, "green")
        return board

    return [
        after(2, "green", board_from("""
               2   0   0   3   1   4
           6                          16
               1   0   0   4   2   0""")),
        after(8, "purple", board_from("""
               2   0   5   3   0   4
           9                          10
               1   0   1   4   0   0""")),
        after(3, "green", SOWN),
        after(8, "green", SOWN),
        check("board after capture(board, 2, 'green')", unchanged, draw_board(SOWN), draw_board, show_board(SOWN, 2)),
    ]


def is_over_checks(rules):
    return [
        check("is_over(board)", lambda board=board: rules.is_over(list(board)), repr(expected), repr, show_board(board))
        for board, expected in [(START, False), (GREEN_EMPTY, True), (PURPLE_EMPTY, True), (ONE_LEFT_EACH, False)]
    ]


def sweep_checks(rules):
    def after(board, expected):
        return check("sweep(board)", lambda: rules.sweep(list(board)), draw_board(expected), draw_board, show_board(board))

    def unchanged():
        board = list(GREEN_EMPTY)
        rules.sweep(board)
        return board

    return [
        after(GREEN_EMPTY, board_from("""
               0   0   0   0   0   0
          31                          17
               0   0   0   0   0   0""")),
        after(PURPLE_EMPTY, board_from("""
               0   0   0   0   0   0
          15                          33
               0   0   0   0   0   0""")),
        after(SWEPT, SWEPT),
        check("board after sweep(board)", unchanged, draw_board(GREEN_EMPTY), draw_board, show_board(GREEN_EMPTY)),
    ]


def winner_checks(rules):
    cases = [
        (SWEPT, "green"),
        (board_from("""
               0   0   0   0   0   0
          28                          20
               0   0   0   0   0   0"""), "purple"),
        (board_from("""
               0   0   0   0   0   0
          24                          24
               0   0   0   0   0   0"""), None),
    ]
    return [
        check("winner(board)", lambda board=board: rules.winner(list(board)), repr(expected), repr, show_board(board))
        for board, expected in cases
    ]


def choose_move_checks(rules):
    def choose(board, player, random, expected):
        return check(
            f"choose_move(board, {player!r}, lambda: {random})",
            lambda: rules.choose_move(list(board), player, lambda: random),
            expected,
            describe_choice(board, player),
            show_board(board),
        )

    return [
        choose(CHOICES, "green", 0, "a pit that gives another turn"),
        choose(CHOICES, "green", 0.99, "a pit that gives another turn"),
        choose(CAPTURE_ONLY, "green", 0.99, "a pit that captures"),
        choose(PURPLE_CHOICES, "purple", 0, "a pit that gives another turn"),
        choose(NEITHER, "green", 0.5, "a pit that does neither"),
        choose(GREEN_EMPTY, "green", 0.5, "None"),
    ]


STEPS = [
    Step("pits_of", "step01_pits_of.py", "List the numbers of a player's six pits.",
         "Start at the first pit: 0 for 'green', 7 for 'purple'. Then for pit in range(first, first + 6): goes over it and the five after it, and pits.append(pit) adds each to a list.",
         "Point at a pit in the bottom row: it lights up, and a click picks up its stones. The stones don't go round yet: they all drop into the store on the right, even the computer's.",
         pits_of_checks),
    Step("store_of", "step02_store_of.py", "Find the number of a player's store.",
         "player == 'green' is True for green and False for purple. An if, or a conditional expression such as 6 if ... else 13, picks one of two numbers.",
         "Each store now has its owner's color and symbol. The computer's stones go into its own store on the left, and the numbers at the top count each player's store.",
         store_of_checks),
    Step("next_pit", "step03_next_pit.py", "Find where the next stone goes, going round the board.",
         "Start with after = pit + 1. The other player is 'purple' if player == 'green' else 'green', and store_of gives you their store. Then turn 14 into 0: after % 14 does that.",
         "Point at a pit: rings show where its stones will go, one pit for each stone, and the last ring has your color. Big pits go round the corner, and past the other store. Sowing still drops every stone in your store, though.",
         next_pit_checks),
    Step("sow", "step04_sow.py", "Drop the stones of a pit one at a time into the pits after it.",
         "last = pit, and a loop that runs once for every stone: for _ in range(stones):. Inside it, last = next_pit(last, player), and add 1 to new_board[last].",
         "Pick a pit: its stones go round one at a time, and the hand shows how many are left. But then it's always the other player's turn, even when your last stone lands in your store.",
         sow_checks),
    Step("is_extra_turn", "step05_is_extra_turn.py", "Tell whether the last stone landed in the player's own store.",
         "Compare last with store_of(player) using ==. That comparison is already True or False, so you can return it.",
         "Point at a pit whose last stone lands in your store: the store lights up. Sow it, and you go again. At the start, the third pit from the left does that.",
         is_extra_turn_checks),
    Step("opposite_pit", "step06_opposite_pit.py", "Find the pit across the board.",
         "0 + 12, 1 + 11 and 5 + 7 are all the same. So you can get the pit across by taking pit away from that number.",
         "Point at a pit whose last stone lands in an empty pit of yours: the pit across lights up, because its stones could be yours. Sowing doesn't take them yet. That's the next step.",
         opposite_pit_checks),
    Step("capture", "step07_capture.py", "Take the stones across when the last stone lands in an empty pit of your own.",
         "last in pits_of(player) tells you whether last is one of the player's pits. Then copy the board with list(board) and change the copy.",
         "Land your last stone in an empty pit on your side: it and the stones across go into your store. The computer captures too, when it happens to.",
         capture_checks),
    Step("is_over", "step08_is_over.py", "Tell whether all the pits on one side are empty.",
         "all(board[pit] == 0 for pit in pits_of('green')) is True when all of green's pits are empty. Do the same for purple, and join the two with or.",
         "Play until one side runs out of stones: the game ends. For now, the stones left in the pits stay there, and the game always calls it a draw.",
         is_over_checks),
    Step("sweep", "step09_sweep.py", "Put the stones left in each player's pits into their store.",
         "Copy the board with list(board). Then a loop over PLAYERS, and inside it a loop over pits_of(player): add new_board[pit] to the store, and set new_board[pit] to 0.",
         "When the game ends, the stones left on the board go into their owner's store, and the numbers at the top count them. It's still always a draw.",
         sweep_checks),
    Step("winner", "step10_winner.py", "Find the player with the bigger store, or None for a draw.",
         "board[store_of('green')] is the number of stones in green's store. Compare the two stores with == and >.",
         "The game says who won when it ends. Can you beat the computer on Easy?",
         winner_checks),
    Step("choose_move", "step11_choose_move.py", "Make the computer go for another turn first, and then for a capture.",
         "A list comprehension keeps the pits for which your test is True: [pit for pit in pits if ...]. For a capture: sown, last = sow(board, pit, player), then compare capture(sown, last, player)[store] with sown[store].",
         "On Medium, the computer takes every extra turn and every capture it can find now. Can you still beat it? Watch out for your empty pits across from its full ones.",
         choose_move_checks),
]
