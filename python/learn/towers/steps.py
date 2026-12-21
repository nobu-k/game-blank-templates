"""The steps of Towers, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.towers.drawing import describe_moves, describe_pegs, draw_pegs
from games.towers.model import Move

SIDE = "the pegs, from the side"


def copy(pegs):
    """New lists for each call, so a function that changes them spoils nothing."""
    return [list(peg) for peg in pegs]


def on_pegs(pegs):
    return [(SIDE, draw_pegs(pegs))]


def start_pegs_checks(rules):
    return [
        check("start_pegs(3)", lambda: rules.start_pegs(3), "[[3, 2, 1], [], []]", describe_pegs),
        check("start_pegs(5)", lambda: rules.start_pegs(5), "[[5, 4, 3, 2, 1], [], []]", describe_pegs),
        check("start_pegs(1)", lambda: rules.start_pegs(1), "[[1], [], []]", describe_pegs),
    ]


def top_disc_checks(rules):
    return [
        check("top_disc([3, 2, 1])", lambda: rules.top_disc([3, 2, 1]), "1"),
        check("top_disc([5, 4])", lambda: rules.top_disc([5, 4]), "4"),
        check("top_disc([2])", lambda: rules.top_disc([2]), "2"),
        check("top_disc([])", lambda: rules.top_disc([]), "0"),
    ]


def move_checks(rules):
    def move_on(pegs, from_, to, expected):
        return check(f"move({describe_pegs(pegs)}, {from_}, {to})", lambda: rules.move(copy(pegs), from_, to), expected, describe_pegs, on_pegs(pegs))

    start = [[3, 2, 1], [], []]

    def unchanged():
        pegs = copy(start)
        rules.move(pegs, 0, 2)
        return pegs

    return [
        move_on(start, 0, 2, "[[3, 2], [], [1]]"),
        move_on([[3, 2], [], [1]], 0, 1, "[[3], [2], [1]]"),
        move_on([[3], [2], [1]], 2, 1, "[[3], [2, 1], []]"),
        check("pegs after move(pegs, 0, 2)", unchanged, describe_pegs(start), describe_pegs, on_pegs(start)),
    ]


def can_move_checks(rules):
    def can(pegs, from_, to, expected):
        return check(f"can_move({describe_pegs(pegs)}, {from_}, {to})", lambda: rules.can_move(copy(pegs), from_, to), repr(expected), repr, on_pegs(pegs))

    return [
        can([[3, 2, 1], [], []], 0, 2, True),
        can([[3, 2], [], [1]], 0, 2, False),
        can([[3, 2], [], [1]], 2, 0, True),
        can([[3, 2], [], [1]], 1, 0, False),
    ]


def is_solved_checks(rules):
    def solved(pegs, size, expected):
        return check(f"is_solved({describe_pegs(pegs)}, {size})", lambda: rules.is_solved(copy(pegs), size), repr(expected), repr, on_pegs(pegs))

    return [
        solved([[3, 2, 1], [], []], 3, False),
        solved([[], [], [3, 2, 1]], 3, True),
        solved([[], [3, 2, 1], []], 3, False),
        solved([[3], [], [2, 1]], 3, False),
        solved([[], [], [4, 3, 2, 1]], 4, True),
    ]


def fewest_moves_checks(rules):
    return [check(f"fewest_moves({size})", lambda size=size: rules.fewest_moves(size), str(moves)) for size, moves in [(1, 1), (2, 3), (3, 7), (7, 127)]]


def spare_of_checks(rules):
    return [
        check(f"spare_of({from_}, {to})", lambda from_=from_, to=to: rules.spare_of(from_, to), str(spare))
        for from_, to, spare in [(0, 2, 1), (0, 1, 2), (2, 0, 1), (1, 2, 0)]
    ]


def solve_checks(rules):
    def plan(size, from_, to, expected):
        tower = list(range(size, 0, -1))
        pegs = [tower if peg == from_ else [] for peg in range(3)]
        return check(f"solve({size}, {from_}, {to})", lambda: rules.solve(size, from_, to), describe_moves(expected), describe_moves, on_pegs(pegs))

    return [
        plan(1, 0, 2, [Move(0, 2)]),
        plan(2, 0, 1, [Move(0, 2), Move(0, 1), Move(2, 1)]),
        plan(3, 0, 2, [Move(0, 2), Move(0, 1), Move(2, 1), Move(0, 2), Move(1, 0), Move(1, 2), Move(0, 2)]),
        plan(2, 2, 0, [Move(2, 1), Move(2, 0), Move(1, 0)]),
        plan(0, 0, 2, []),
    ]


def rating_checks(rules):
    return [
        check(f"rating({moves}, {size})", lambda moves=moves, size=size: rules.rating(moves, size), repr(expected))
        for moves, size, expected in [(7, 3, "Perfect!"), (10, 3, "Very good"), (14, 3, "Good"), (15, 3, "Solved"), (31, 5, "Perfect!")]
    ]


STEPS = [
    Step("start_pegs", "step01_start_pegs.py", "Stack all the discs on the left peg, the largest at the bottom.",
         "Make a list with tower = [], and a for loop over range(size, 0, -1), which counts down from size to 1, that puts each number on with tower.append(disc). Then return [tower, [], []].",
         "The whole tower stands on the left peg. Pick 3 to 7 discs under the board. Now click the left peg: the wrong disc comes up! That's next.",
         start_pegs_checks),
    Step("top_disc", "step02_top_disc.py", "Find the disc on top of a peg.",
         "len(peg) is how many discs a peg has, and peg[-1] is the last one. An if statement can deal with the empty peg first.",
         "Click the left peg, or press 1: the top disc comes up. Click it again to put it down. It can't go on another peg yet.",
         top_disc_checks),
    Step("move", "step03_move.py", "Move the top disc of one peg onto another.",
         "[list(peg) for peg in pegs] makes new pegs: a copy of each list. On the copies, moved[from_].pop() takes the last disc off peg from_ and gives it to you, and moved[to].append(disc) puts it on top of peg to.",
         "Lift a disc and click another peg, or drag it there: it moves! Keys 1, 2 and 3 work too. But any disc can go anywhere, even on a smaller one. That's next.",
         move_checks),
    Step("can_move", "step04_can_move.py", "Decide whether a disc may go on a peg.",
         "Start with disc = top_disc(pegs[from_]) and below = top_disc(pegs[to]). Then go down the list in the file with an if for each point.",
         "Lift a disc: an arrow points at each peg it may go to, and a cross marks each peg it may not go to. Now get the whole tower onto the right peg.",
         can_move_checks),
    Step("is_solved", "step05_is_solved.py", "Find out whether the whole tower is on the right peg.",
         "The right peg is pegs[2]. It holds every disc when its len() is size. A comparison such as a == b is already True or False, so you can return it.",
         "Get the whole tower onto the right peg: the game ends, and Best keeps your fewest moves for each number of discs.",
         is_solved_checks),
    Step("fewest_moves", "step06_fewest_moves.py", "Work out the fewest moves that take a tower across.",
         "In Python, 2 ** size is 2 multiplied by itself size times. Then take away 1.",
         "Fewest at the top shows the real minimum now: 7 moves for 3 discs, and 127 for 7. Can you move 3 discs in 7?",
         fewest_moves_checks),
    Step("spare_of", "step07_spare_of.py", "Find the third peg: the one that is neither from_ nor to.",
         "Loop over range(3) and return the peg that is neither from_ nor to. Or take a shortcut: 0 + 1 + 2 is 3.",
         "Press Watch: the solver takes the two smallest discs over to the right peg, by way of the spare peg in the middle. Then it stops: that's all it knows so far.",
         spare_of_checks),
    Step("solve", "step08_solve.py", "List every move that takes a tower from one peg to another.",
         "before + [Move(from_, to)] + after joins three lists into one. If you see a RecursionError, the function never stops calling itself: check point 1, and that each call has size - 1.",
         "Press Watch and see your solver move the whole tower, in the fewest moves there can be. Try it with 7 discs: 127 moves!",
         solve_checks),
    Step("rating", "step09_rating.py", "Rate a finished game.",
         "Start with fewest = fewest_moves(size). Then a row of if statements, each with its own return, from the best rating down. The last line returns what's left over.",
         "Finish a game, or let Watch finish one: the panel rates it now. Perfect! takes the fewest moves there can be.",
         rating_checks),
]
