"""The steps of Code Breaker, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.codebreaker.drawing import describe_codes, describe_history, in_colors
from games.codebreaker.model import Answer, Turn
from games.shared.checks import Step, check


def numbers(*values):
    """A random that gives these numbers, one after the other, again and again."""
    state = {"next": 0}

    def random():
        value = values[state["next"] % len(values)]
        state["next"] += 1
        return value

    return random


SOME_CODES = [
    [0, 0, 1, 1],
    [0, 1, 2, 3],
    [1, 1, 0, 0],
    [2, 2, 2, 2],
    [0, 0, 0, 0],
    [3, 2, 1, 0],
]


def turn(guess, right_place, wrong_place):
    return Turn(guess, Answer(right_place, wrong_place))


TWO_REDS = [turn([0, 0, 0, 0], 2, 0)]
THEN_SWAPPED = [*TWO_REDS, turn([1, 1, 0, 0], 0, 4)]
ALL_WRONG_PLACE = [turn([0, 1, 2, 3], 0, 4)]


def add_peg_checks(rules):
    def unchanged():
        guess = [0, 1]
        rules.add_peg(guess, 4)
        return guess

    return [
        check("add_peg([], 2)", lambda: rules.add_peg([], 2), "[2]"),
        check("add_peg([0, 1], 5)", lambda: rules.add_peg([0, 1], 5), "[0, 1, 5]"),
        check("add_peg([0, 1, 2, 3], 4), where the guess is full", lambda: rules.add_peg([0, 1, 2, 3], 4), "[0, 1, 2, 3]"),
        check("guess after add_peg(guess, 4), where guess is [0, 1]", unchanged, "[0, 1]"),
    ]


def remove_peg_checks(rules):
    def unchanged():
        guess = [3, 1, 4]
        rules.remove_peg(guess)
        return guess

    return [
        check("remove_peg([3, 1, 4])", lambda: rules.remove_peg([3, 1, 4]), "[3, 1]"),
        check("remove_peg([5])", lambda: rules.remove_peg([5]), "[]"),
        check("remove_peg([])", lambda: rules.remove_peg([]), "[]"),
        check("guess after remove_peg(guess), where guess is [3, 1, 4]", unchanged, "[3, 1, 4]"),
    ]


def is_complete_checks(rules):
    return [
        check("is_complete([0, 1, 2, 3])", lambda: rules.is_complete([0, 1, 2, 3]), "True"),
        check("is_complete([5, 5, 5])", lambda: rules.is_complete([5, 5, 5]), "False"),
        check("is_complete([])", lambda: rules.is_complete([]), "False"),
    ]


def random_code_checks(rules):
    return [
        check("random_code(4, 6, lambda: 0)", lambda: rules.random_code(4, 6, lambda: 0), "[0, 0, 0, 0]"),
        check("random_code(4, 6, lambda: 0.5)", lambda: rules.random_code(4, 6, lambda: 0.5), "[3, 3, 3, 3]"),
        check(
            "random_code(3, 6, random), where random() gives 0.1, then 0.4 and 0.99",
            lambda: rules.random_code(3, 6, numbers(0.1, 0.4, 0.99)),
            "[0, 2, 5]",
        ),
        check(
            "random_code(5, 2, random), where random() gives 0.9, then 0.2, 0.6, 0.4 and 0.5",
            lambda: rules.random_code(5, 2, numbers(0.9, 0.2, 0.6, 0.4, 0.5)),
            "[1, 0, 1, 0, 1]",
        ),
    ]


def exact_matches_checks(rules):
    def match(code, guess, expected):
        return check(f"exact_matches({code!r}, {guess!r})", lambda: rules.exact_matches(code, guess), repr(expected), repr, in_colors(code, guess))

    return [
        match([0, 1, 2, 3], [0, 1, 2, 3], 4),
        match([0, 1, 2, 3], [3, 2, 1, 0], 0),
        match([0, 2, 2, 3], [0, 0, 2, 5], 2),
        match([4, 0, 0, 5], [1, 2, 3, 5], 1),
    ]


def color_counts_checks(rules):
    return [
        check("color_counts([0, 2, 2, 5])", lambda: rules.color_counts([0, 2, 2, 5]), "[1, 0, 2, 0, 0, 1]"),
        check("color_counts([3, 3, 3, 3])", lambda: rules.color_counts([3, 3, 3, 3]), "[0, 0, 0, 4, 0, 0]"),
        check("color_counts([])", lambda: rules.color_counts([]), "[0, 0, 0, 0, 0, 0]"),
    ]


def answer_checks(rules):
    def respond(code, guess, expected):
        return check(f"answer({code!r}, {guess!r})", lambda: rules.answer(code, guess), repr(expected), repr, in_colors(code, guess))

    def unchanged():
        code = [0, 0, 1, 1]
        guess = [1, 1, 1, 0]
        rules.answer(code, guess)
        return f"code: {code!r}, guess: {guess!r}"

    return [
        respond([0, 1, 2, 3], [0, 1, 2, 3], Answer(right_place=4, wrong_place=0)),
        respond([0, 1, 2, 3], [3, 2, 1, 0], Answer(right_place=0, wrong_place=4)),
        respond([0, 1, 2, 3], [0, 0, 0, 0], Answer(right_place=1, wrong_place=0)),
        respond([0, 2, 3, 3], [2, 0, 2, 2], Answer(right_place=0, wrong_place=2)),
        check(
            "code and guess after answer(code, guess), where code is [0, 0, 1, 1] and guess is [1, 1, 1, 0]",
            unchanged,
            "code: [0, 0, 1, 1], guess: [1, 1, 1, 0]",
            str,
        ),
    ]


def is_solved_checks(rules):
    def solved(right_place, wrong_place, expected):
        answer = Answer(right_place, wrong_place)
        return check(f"is_solved({answer!r})", lambda: rules.is_solved(answer), repr(expected))

    return [solved(4, 0, True), solved(3, 0, False), solved(0, 4, False), solved(2, 2, False)]


def describe_count(codes) -> str:
    if not isinstance(codes, list):
        return repr(codes)
    different = len({repr(code) for code in codes}) == len(codes)
    return f"{len(codes)} codes, {'all different' if different else 'some of them the same'}"


def all_codes_checks(rules):
    return [
        check("all_codes(1, 3)", lambda: rules.all_codes(1, 3), describe_codes([[0], [1], [2]]), describe_codes),
        check("all_codes(2, 2)", lambda: rules.all_codes(2, 2), describe_codes([[0, 0], [0, 1], [1, 0], [1, 1]]), describe_codes),
        check(
            "all_codes(3, 2)",
            lambda: rules.all_codes(3, 2),
            describe_codes([[0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1], [1, 0, 0], [1, 0, 1], [1, 1, 0], [1, 1, 1]]),
            describe_codes,
        ),
        check("all_codes(4, 6)", lambda: rules.all_codes(4, 6), "1296 codes, all different", describe_count),
    ]


def still_possible_checks(rules):
    def keep(history, expected):
        context = [("codes", describe_codes(SOME_CODES)), ("history", describe_history(history))]
        return check("still_possible(codes, history)", lambda: rules.still_possible(SOME_CODES, history), describe_codes(expected), describe_codes, context)

    def unchanged():
        codes = [list(code) for code in SOME_CODES]
        rules.still_possible(codes, TWO_REDS)
        return codes

    return [
        keep([], SOME_CODES),
        keep(TWO_REDS, [[0, 0, 1, 1], [1, 1, 0, 0]]),
        keep(THEN_SWAPPED, [[0, 0, 1, 1]]),
        keep(ALL_WRONG_PLACE, [[3, 2, 1, 0]]),
        check("codes after still_possible(codes, history)", unchanged, describe_codes(SOME_CODES), describe_codes),
    ]


STEPS = [
    Step("add_peg", "step01_add_peg.py", "Put the color you picked at the end of the guess, unless it is full.",
         "guess + [color] is a new list with color at the end. Check len(guess) < CODE_LENGTH first, and return guess "
         "as it is when it’s full.",
         "Click the colors, or press the keys 1 to 6: pegs fill the row, four at most. There’s no taking them back yet.",
         add_peg_checks),
    Step("remove_peg", "step02_remove_peg.py", "Take the last peg off the guess.",
         "guess[0:len(guess) - 1] is a new list with every peg but the last one, and guess[:-1] is a shorter way to "
         "write it. For an empty guess, len(guess) - 1 is -1. Try it: what does [][:-1] give?",
         "Pick a few colors, then press Backspace or the button next to the colors: the last peg comes off. "
         "The Check button doesn’t work yet.",
         remove_peg_checks),
    Step("is_complete", "step03_is_complete.py", "Find out whether the guess has all its pegs.",
         "Compare len(guess) with CODE_LENGTH using ==, and return the result.",
         "Fill a row and press Check, or Enter: the guess stays on the board and the next row opens. No markers yet, "
         "and after 10 guesses the code shows: four reds, every time.",
         is_complete_checks),
    Step("random_code", "step04_random_code.py", "Make a code of random colors.",
         "Start with an empty list: code = []. In a loop that runs length times, for _ in range(length):, append "
         "int(random() * colors). Then return the list.",
         "Press Give up to see the hidden code, then New game and Give up again: a new code every time.",
         random_code_checks),
    Step("exact_matches", "step05_exact_matches.py", "Count the places where the code and the guess have the same color.",
         "Make a counter, count = 0. Loop with for i in range(len(code)):, and add 1 to count when code[i] == guess[i]. "
         "Return count after the loop.",
         "Make a guess: it gets a dot for every peg of the right color in the right place. A right color in the wrong "
         "place doesn’t get anything yet.",
         exact_matches_checks),
    Step("color_counts", "step06_color_counts.py", "Count how many times each color is in a list.",
         "for color in pegs: goes through the colors of the list one by one. Inside, counts[color] += 1 adds 1 to that "
         "color’s count.",
         "Rings now show right colors in the wrong place. But guess four pegs of one color: if it’s in the code, you get "
         "four markers. Four pegs of the same color can’t be in the wrong place! You fix that next.",
         color_counts_checks),
    Step("answer", "step07_answer.py",
         "Count the right colors in the right place and in the wrong place, each color only as often as it is in the code.",
         "in_code = color_counts(code) and in_guess = color_counts(guess). Loop over the colors with for color in range(6):, "
         "adding min(in_code[color], in_guess[color]) to a total. Then wrong_place is the total minus right_place.",
         "Guess four pegs of one color again: now you only get dots, one for each time that color is in the code. "
         "Crack the code! The game doesn’t notice yet when you do.",
         answer_checks),
    Step("is_solved", "step08_is_solved.py", "Find out whether an answer means the code is cracked.",
         "answer.right_place is the number of dots. Compare it with CODE_LENGTH.",
         "Crack the code: the game ends, tells you how many guesses you took and remembers your best. "
         "Can you do it in five?",
         is_solved_checks),
    Step("all_codes", "step09_all_codes.py", "Make a list of every code there is.",
         "Two loops inside a third one: the outer loop runs length times, the one inside it goes through codes, and the "
         "innermost one through the colors. Remember to put codes = longer after the inner loops.",
         "Set Possible codes to Show: before your first guess, 1,296 codes could be the hidden one. "
         "The number doesn’t go down yet.",
         all_codes_checks),
    Step("still_possible", "step10_still_possible.py",
         "Keep the codes that would have given the same answer to every guess so far.",
         "[code for code in codes if all(... for turn in history)]. Inside all(), compare "
         "answer(code, turn.guess).right_place with turn.answer.right_place, and the same for wrong_place, joined "
         "with and. Or compare the two answers whole: == on two Answers compares both their numbers.",
         "Make a guess: the Possible number drops to the codes that fit every answer so far. When it says 1, you know "
         "the code. Now crack it in as few guesses as you can!",
         still_possible_checks),
]
