"""The steps of Memory, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.memory.drawing import cards_from, describe_cards
from games.memory.model import Card, Move
from games.shared.checks import Step, check


def on_table(cards):
    return [("cards", describe_cards(cards))]


def sequence(*values):
    """Gives the numbers in values one after the other, for a random() that can be checked."""
    state = {"next": 0}

    def random() -> float:
        value = values[state["next"] % len(values)]
        state["next"] += 1
        return value

    return random


NONE = "0 down, 1 down, 0 down, 1 down"
ONE_UP = "0 up, 1 down, 0 down, 1 down"
PAIR_UP = "0 up, 1 down, 0 up, 1 down"
TWO_DIFFERENT_UP = "0 up, 1 up, 0 down, 1 down"
FOUND_AND_ONE_UP = "0 found, 1 up, 0 found, 1 down"
LAST_PAIR_UP = "0 found, 1 up, 0 found, 1 up"
ALL_FOUND = "0 found, 1 found, 0 found, 1 found"
LATER_TURN = "2 down, 0 found, 1 up, 0 found, 2 up, 1 down"

TABLE = """ 0   1   2   3
 4   5   6   7
 8   9  10  11
12  13  14  15"""


def can_flip_checks(rules):
    def flip(cards, index, where, expected):
        return check(
            f"can_flip(cards, {index}), where {where}",
            lambda: rules.can_flip(cards_from(cards), index),
            repr(expected),
            repr,
            on_table(cards_from(cards)),
        )

    return [
        flip(NONE, 0, "all cards are down", True),
        flip(ONE_UP, 0, "card 0 is already up", False),
        flip(TWO_DIFFERENT_UP, 2, "two cards are up", False),
        flip(FOUND_AND_ONE_UP, 3, "a pair is found and one card is up", True),
        flip(FOUND_AND_ONE_UP, 0, "card 0 is found", False),
    ]


def make_pairs_checks(rules):
    return [
        check(f"make_pairs({count})", lambda count=count: rules.make_pairs(count), expected)
        for count, expected in [
            (1, "[0, 0]"),
            (3, "[0, 0, 1, 1, 2, 2]"),
            (0, "[]"),
            (8, "[0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]"),
        ]
    ]


def is_match_checks(rules):
    def match(first, second, expected):
        return check(f"is_match({first!r}, {second!r})", lambda: rules.is_match(first, second), repr(expected))

    return [
        match(Card(3, "up"), Card(3, "up"), True),
        match(Card(3, "up"), Card(5, "up"), False),
        match(Card(0, "up"), Card(0, "up"), True),
    ]


def end_turn_checks(rules):
    def end(cards, where, expected):
        return check(
            f"end_turn(cards), where {where}",
            lambda: rules.end_turn(cards_from(cards)),
            describe_cards(cards_from(expected)),
            describe_cards,
            on_table(cards_from(cards)),
        )

    def unchanged():
        cards = cards_from(PAIR_UP)
        rules.end_turn(cards)
        return cards

    return [
        end(PAIR_UP, "the two cards that are up are a pair", "0 found, 1 down, 0 found, 1 down"),
        end(TWO_DIFFERENT_UP, "the two cards that are up are not a pair", NONE),
        end(LATER_TURN, "a pair is found already", "2 down, 0 found, 1 down, 0 found, 2 down, 1 down"),
        end(LAST_PAIR_UP, "the last pair is up", ALL_FOUND),
        check("cards after end_turn(cards)", unchanged, describe_cards(cards_from(PAIR_UP)), describe_cards),
    ]


def shuffle_checks(rules):
    def unchanged():
        numbers = [1, 2, 3, 4]
        rules.shuffle(numbers, lambda: 0)
        return numbers

    return [
        check("shuffle([1, 2, 3, 4], lambda: 0)", lambda: rules.shuffle([1, 2, 3, 4], lambda: 0), "[2, 3, 4, 1]"),
        check("shuffle([1, 2, 3, 4], lambda: 0.5)", lambda: rules.shuffle([1, 2, 3, 4], lambda: 0.5), "[1, 4, 2, 3]"),
        check(
            "shuffle([1, 2, 3, 4, 5, 6], random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7",
            lambda: rules.shuffle([1, 2, 3, 4, 5, 6], sequence(0.9, 0.1, 0.6, 0.3, 0.7)),
            "[4, 2, 5, 3, 1, 6]",
        ),
        check("numbers after shuffle(numbers, lambda: 0)", unchanged, "[1, 2, 3, 4]"),
    ]


def pairs_found_checks(rules):
    def count(cards, where, expected):
        return check(f"pairs_found(cards), where {where}", lambda: rules.pairs_found(cards_from(cards)), repr(expected), repr, on_table(cards_from(cards)))

    return [
        count(NONE, "all cards are down", 0),
        count(FOUND_AND_ONE_UP, "a pair is found and one card is up", 1),
        count(LAST_PAIR_UP, "a pair is found and the last pair is up", 1),
        count(ALL_FOUND, "all cards are found", 2),
    ]


def turns_taken_checks(rules):
    return [check(f"turns_taken({flips})", lambda flips=flips: rules.turns_taken(flips), repr(turns)) for flips, turns in [(0, 0), (2, 1), (7, 3), (36, 18)]]


def is_won_checks(rules):
    def won(cards, where, expected):
        return check(f"is_won(cards), where {where}", lambda: rules.is_won(cards_from(cards)), repr(expected), repr, on_table(cards_from(cards)))

    return [
        won(ALL_FOUND, "all cards are found", True),
        won(FOUND_AND_ONE_UP, "a card is still down", False),
        won(LAST_PAIR_UP, "the last pair is up, but not found yet", False),
    ]


def best_after_checks(rules):
    return [
        check(f"best_after({best!r}, {turns})", lambda best=best, turns=turns: rules.best_after(best, turns), repr(expected))
        for best, turns, expected in [(None, 20, 20), (15, 20, 15), (15, 12, 12), (15, 15, 15)]
    ]


def move_cursor_checks(rules):
    def move(index, by, expected):
        return check(
            f"move_cursor({index}, {by!r}, 4)",
            lambda: rules.move_cursor(index, by, 4),
            repr(expected),
            repr,
            [("the cards on a table of 4 × 4", TABLE)],
        )

    return [
        move(5, Move(col=1, row=0), 6),
        move(5, Move(col=0, row=1), 9),
        move(5, Move(col=-1, row=0), 4),
        move(3, Move(col=1, row=0), 3),
        move(12, Move(col=0, row=1), 12),
    ]


STEPS = [
    Step("can_flip", "step01_can_flip.py", "Let a card be turned over when it is face down and fewer than two cards are up.",
         "cards[index].status is the status of the clicked card. To count the cards that are 'up', loop over them, or use len([card for card in cards if ...]). Put the two conditions together with and.",
         "Click a card, then another: they turn over, wait a moment and turn back. Every card shows the same picture. You'll fix that next.",
         can_flip_checks),
    Step("make_pairs", "step02_make_pairs.py", "Make a list with every picture in it twice.",
         "Loop over the pictures instead of the cards, with for picture in range(pair_count), and append each one twice. Or keep the loop over the cards and work out the picture of each with card // 2.",
         "Turn over some cards: every picture is there twice, and the two cards of a pair lie side by side.",
         make_pairs_checks),
    Step("is_match", "step03_is_match.py", "Find out whether two cards are a pair.",
         "first.picture is the picture of the first card. Compare it with == and return the result.",
         "Turn over the two cards of a pair: they rise a little, and the line under the board says it's a pair. Then they still turn back. You'll fix that next.",
         is_match_checks),
    Step("end_turn", "step04_end_turn.py", "Keep a pair face up as 'found', and turn two different cards face down.",
         "After the list comprehension, face_up[0] and face_up[1] are the two cards to give to is_match. To pick one of two values, write 'found' if condition else 'down'. It gives 'found' when the condition is true, and 'down' when it isn't.",
         "Find a pair: now it stays face up. Find them all! It's easy while they lie side by side.",
         end_turn_checks),
    Step("shuffle", "step05_shuffle.py", "Mix up a list of numbers.",
         "range(len(result) - 1, 0, -1) counts down from the last position to 1. Python swaps two items in one line: result[i], result[j] = result[j], result[i].",
         "The pairs are mixed up: now you need a good memory! Press New game for another deal.",
         shuffle_checks),
    Step("pairs_found", "step06_pairs_found.py", "Count the pairs that have been found.",
         "len([card for card in cards if ...]) counts the cards for which your test is true. Test for card.status == 'found', then divide by 2 with //. A single / would give 1.0 instead of 1.",
         "The Pairs number at the top counts up each time you find a pair.",
         pairs_found_checks),
    Step("turns_taken", "step07_turns_taken.py", "Work out how many turns two flips at a time make.",
         "// divides and rounds down, so half a turn doesn't count: 7 // 2 is 3.",
         "The Turns number counts your turns: it goes up each time you turn over the second card.",
         turns_taken_checks),
    Step("is_won", "step08_is_won.py", "Find out whether every pair has been found.",
         "all(...) is True when your test is true for every card: all(card.status == 'found' for card in cards). Or compare your pairs_found(cards) with the number of pairs: len(cards) // 2.",
         "Find every pair: the game is over and tells you how many turns you took. Try to beat that!",
         is_won_checks),
    Step("best_after", "step09_best_after.py", "Keep the fewest turns as the best score.",
         "Check for None first, with best is None. min(a, b) gives the smaller of two numbers. Watch out: min(None, 20) doesn't work, because Python can't compare None with a number.",
         "Win a game: Best shows your turns, and the game remembers them, even after you close it. Each size has its own best.",
         best_after_checks),
    Step("move_cursor", "step10_move_cursor.py", "Move the keyboard cursor one card, but never off the table.",
         "% gives what is left over after a division: 6 % 4 is 2, so card 6 is in column 2, and 6 // 4 is 1, so it is in row 1. Check the four edges with or, which is True when any one of them is true.",
         "Press an arrow key: a white frame shows which card you're on. Move it with the arrow keys and turn cards over with Enter. No mouse needed.",
         move_cursor_checks),
]
