"""The steps of Echo, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.echo.drawing import describe_all, timeline
from games.shared.checks import Step, check

PADS = [
    ("the pads", "pad 0: red circle\npad 1: blue triangle\npad 2: yellow diamond\npad 3: purple star"),
]

KEYS = [
    ("the keys of the pads", "pad 0: '1' or 'up'\npad 1: '2' or 'right'\npad 2: '3' or 'left'\npad 3: '4' or 'down'"),
]

PLAYBACK = [2, 0, 0, 3]


def describe_speed(speed) -> str:
    """Speeds as Python writes a float, so 2 and 2.0 look the same."""
    if isinstance(speed, (int, float)) and not isinstance(speed, bool):
        return repr(float(speed))
    return repr(speed)


def pad_for_key_checks(rules):
    def keys(names, expected):
        return check(
            "pad_for_key(key) for the keys " + ", ".join(map(repr, names)),
            lambda: [rules.pad_for_key(name) for name in names],
            expected,
            describe_all,
            KEYS,
        )

    return [
        keys(["1", "2", "3", "4"], "0, 1, 2, 3"),
        keys(["up", "right", "left", "down"], "0, 1, 2, 3"),
        keys(["5", "0", "a", "return"], "None, None, None, None"),
    ]


def is_round_complete_checks(rules):
    cases = [
        ([2, 0, 3], [2, 0], False),
        ([2, 0, 3], [2, 0, 3], True),
        ([1], [1], True),
        ([1], [], False),
    ]
    return [
        check(
            f"is_round_complete({sequence!r}, {presses!r})",
            lambda sequence=sequence, presses=presses: rules.is_round_complete(list(sequence), list(presses)),
            repr(expected),
        )
        for sequence, presses, expected in cases
    ]


def extend_sequence_checks(rules):
    def extend(sequence, random, expected):
        return check(
            f"extend_sequence({sequence!r}, lambda: {random})",
            lambda: rules.extend_sequence(list(sequence), lambda: random),
            repr(expected),
            repr,
            PADS,
        )

    def unchanged():
        sequence = [2, 0]
        rules.extend_sequence(sequence, lambda: 0.5)
        return sequence

    return [
        extend([], 0, [0]),
        extend([2, 0], 0.5, [2, 0, 2]),
        extend([2, 0], 0.99, [2, 0, 3]),
        extend([1, 1, 1], 0.3, [1, 1, 1, 1]),
        check("sequence after extend_sequence(sequence, lambda: 0.5), where sequence is [2, 0]", unchanged, "[2, 0]"),
    ]


def is_correct_so_far_checks(rules):
    cases = [
        ([], True, "nothing pressed yet"),
        ([2, 0], True, "both right"),
        ([2, 1], False, "the second press is wrong"),
        ([1, 0], False, "the first press is wrong"),
        ([2, 0, 3], True, "all right"),
    ]
    return [
        check(
            f"is_correct_so_far([2, 0, 3], {presses!r}): {where}",
            lambda presses=presses: rules.is_correct_so_far([2, 0, 3], list(presses)),
            repr(expected),
        )
        for presses, expected, where in cases
    ]


def lit_pad_at_checks(rules):
    def at(seconds, speed, expected, where=""):
        return check(
            f"lit_pad_at({PLAYBACK!r}, {seconds}, {speed}){where}",
            lambda: rules.lit_pad_at(list(PLAYBACK), seconds, speed),
            repr(expected),
            repr,
            [(f"the playback at {speed} {'pad' if speed == 1 else 'pads'} a second (. means none)", timeline(PLAYBACK, speed))],
        )

    return [
        at(0, 1, 2, ", at the start"),
        at(1.5, 1, 0),
        at(1.8, 1, None, ", between the two 0s"),
        at(4.2, 1, None, ", after the end"),
        at(1.6, 2, 3, ", twice as fast"),
    ]


def speed_for_checks(rules):
    return [
        check(f"speed_for({round_})", lambda round_=round_: rules.speed_for(round_), repr(speed), describe_speed)
        for round_, speed in [(1, 2.0), (2, 2.25), (5, 3.0), (9, 4.0), (20, 4.0)]
    ]


def best_after_checks(rules):
    return [
        check(f"best_after({best}, {score})", lambda best=best, score=score: rules.best_after(best, score), repr(expected))
        for best, score, expected in [(0, 4, 4), (7, 4, 7), (7, 9, 9), (5, 5, 5)]
    ]


STEPS = [
    Step("pad_for_key", "step01_pad_for_key.py", "Make the keys 1 to 4 and the arrow keys press the pads.",
         "Write one if for each pad. or means “or”, so key == '1' or key == 'up' is True for either key. After the four ifs, return None for every other key.",
         "Press the keys 1 to 4, or the arrow keys: each one lights up its pad. Then press Start, watch the pad and press it back. The round doesn't end yet: that comes next.",
         pad_for_key_checks),
    Step("is_round_complete", "step02_is_round_complete.py", "Find out whether as many pads were pressed as the sequence has.",
         "len(sequence) is how many pads the game showed. Compare it with len(presses) using ==, and return what that gives.",
         "Press Start and press the pad back: the next round starts, one pad longer, and Score goes up. For now every pad is the red circle, and any pad you press counts.",
         is_round_complete_checks),
    Step("extend_sequence", "step03_extend_sequence.py", "Add one random pad to the end of the sequence.",
         "Call random() once, multiply what it gives by 4 and drop the part after the decimal point with int(). Use the number you get in place of the 0.",
         "Press New game: each round adds a random pad now. The game only lights up the newest one, so remember the ones before it! Any pad you press still counts.",
         extend_sequence_checks),
    Step("is_correct_so_far", "step04_is_correct_so_far.py", "Find out whether every press so far is the right pad.",
         "for i in range(len(presses)): goes through every press. presses[i] != sequence[i] is True when press number i is wrong.",
         "Press a wrong pad: the game is over, and a ring marks the pad that was due. How far can you get while only the newest pad lights up?",
         is_correct_so_far_checks),
    Step("lit_pad_at", "step05_lit_pad_at.py", "Find which pad is lit at a moment of the playback.",
         "Follow the numbered plan in the file, one line for each point. A place of len(sequence) or more is past the end, because the last pad is at len(sequence) - 1.",
         "Press New game: now the game plays the whole sequence, one pad after the other. The same pad twice in a row blinks twice.",
         lit_pad_at_checks),
    Step("speed_for", "step06_speed_for.py", "Make each round play a little faster, up to 4 pads a second.",
         "Start from 2 and add 0.25 for each round after the first: (round - 1) * 0.25. min(a, b) gives the smaller of two numbers, so min(speed, 4) is never more than 4.",
         "Play on to round 4 or 5: the pads light up a little faster each round.",
         speed_for_checks),
    Step("best_after", "step07_best_after.py", "Keep the higher score as the best.",
         "max(a, b) gives the higher of two numbers. An if that compares the two works too.",
         "Finish a game: Best shows your score, and the game remembers it, even after you close it. Beat it to get a New best badge.",
         best_after_checks),
]
