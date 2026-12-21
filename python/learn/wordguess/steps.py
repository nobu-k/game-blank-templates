"""The steps of Word Guess, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.wordguess.model import Entry, Streak

SOME_WORDS = [
    Entry("CAT", "Animals"),
    Entry("APPLE", "Food"),
    Entry("PARK", "Places"),
    Entry("KITE", "Toys"),
]

WORDS_CONTEXT = [("words", "\n".join(f"{index}  {entry.word} ({entry.category})" for index, entry in enumerate(SOME_WORDS)))]


def masked_word_checks(rules):
    def mask(word, guessed, expected):
        return check(f"masked_word({word!r}, {guessed!r})", lambda: rules.masked_word(word, list(guessed)), repr(expected))

    return [
        mask("BANANA", [], "______"),
        mask("BANANA", ["A"], "_A_A_A"),
        mask("PUPPY", ["P", "E", "Y"], "P_PPY"),
        mask("CAT", ["T", "C", "A"], "CAT"),
    ]


def letter_for_key_checks(rules):
    return [
        check(f"letter_for_key({key!r})", lambda key=key: rules.letter_for_key(key), repr(expected))
        for key, expected in [("a", "A"), ("Q", "Q"), ("return", None), ("7", None)]
    ]


def is_miss_checks(rules):
    return [
        check(f"is_miss({word!r}, {letter!r})", lambda word=word, letter=letter: rules.is_miss(word, letter), repr(expected))
        for word, letter, expected in [("CAT", "B", True), ("CAT", "A", False), ("BANANA", "N", False)]
    ]


def misses_left_checks(rules):
    def count(word, guessed, chances, expected):
        return check(f"misses_left({word!r}, {guessed!r}, {chances})", lambda: rules.misses_left(word, list(guessed), chances), repr(expected))

    return [
        count("CAT", [], 7, 7),
        count("CAT", ["A", "B"], 7, 6),
        count("CAT", ["X", "C", "Y", "Z"], 7, 4),
        count("BANANA", ["A", "N", "B"], 7, 7),
        count("CAT", ["B", "D", "E"], 3, 0),
    ]


def add_guess_checks(rules):
    def add(guessed, letter, expected):
        return check(f"add_guess({guessed!r}, {letter!r})", lambda: rules.add_guess(list(guessed), letter), repr(expected))

    def unchanged():
        guessed = ["A", "B"]
        rules.add_guess(guessed, "C")
        return guessed

    return [
        add([], "A", ["A"]),
        add(["A", "B"], "C", ["A", "B", "C"]),
        add(["A", "B"], "A", ["A", "B"]),
        add(["A", "B"], "B", ["A", "B"]),
        check("guessed after add_guess(guessed, 'C'), where guessed is ['A', 'B']", unchanged, repr(["A", "B"])),
    ]


def letter_state_checks(rules):
    return [
        check(f"letter_state('CAT', ['A', 'B'], {letter!r})", lambda letter=letter: rules.letter_state("CAT", ["A", "B"], letter), repr(expected))
        for letter, expected in [("A", "right"), ("B", "wrong"), ("T", "unused"), ("Z", "unused")]
    ]


def is_won_checks(rules):
    def won(word, guessed, expected):
        return check(f"is_won({word!r}, {guessed!r})", lambda: rules.is_won(word, list(guessed)), repr(expected))

    return [
        won("CAT", ["C", "A", "T"], True),
        won("CAT", ["T", "X", "A", "C"], True),
        won("CAT", ["C", "A"], False),
        won("BANANA", ["N", "A", "B"], True),
        won("CAT", [], False),
    ]


def pick_word_checks(rules):
    return [
        check(f"pick_word(words, lambda: {number})", lambda number=number: rules.pick_word(list(SOME_WORDS), lambda: number), repr(SOME_WORDS[expected]), repr, WORDS_CONTEXT)
        for number, expected in [(0, 0), (0.5, 2), (0.3, 1), (0.99, 3)]
    ]


def streak_after_checks(rules):
    def after(current, best, won, expected):
        streak = Streak(current, best)
        return check(f"streak_after({streak!r}, {won})", lambda: rules.streak_after(streak, won), repr(expected))

    def unchanged():
        streak = Streak(2, 5)
        rules.streak_after(streak, True)
        return streak

    return [
        after(2, 5, True, Streak(3, 5)),
        after(5, 5, True, Streak(6, 6)),
        after(3, 5, False, Streak(0, 5)),
        after(0, 0, True, Streak(1, 1)),
        check("streak after streak_after(streak, True), where streak is Streak(current=2, best=5)", unchanged, repr(Streak(2, 5))),
    ]


STEPS = [
    Step("masked_word", "step01_masked_word.py",
         "Show the letters that were guessed, and a blank for every other letter of the word.",
         "Start with shown = ''. Then for letter in word:, add the letter to shown if letter in guessed, and BLANK if "
         "not. Return shown after the loop.",
         "Click letters under the board: the ones in the word show up on its tiles, in every place they are. The line "
         "under the board says yes to every letter, even wrong ones. You’ll fix that in step 3.",
         masked_word_checks),
    Step("letter_for_key", "step02_letter_for_key.py",
         "Turn a key into a capital letter, or None if it isn’t a letter key.",
         "Put key.upper() in a variable, letter. If len(key) == 1 and letter in ALPHABET, return letter. Otherwise, "
         "return None.",
         "Type letters on your keyboard: they work like clicking the keys under the board.",
         letter_for_key_checks),
    Step("is_miss", "step03_is_miss.py",
         "Find out whether a letter is not in the word.",
         "letter in word is True when the letter is in the word. You want the opposite: letter not in word.",
         "Guess a letter that isn’t in the word: the line under the board says so, and the letter is listed beside "
         "the balloons. No balloon pops yet.",
         is_miss_checks),
    Step("misses_left", "step04_misses_left.py",
         "Count the balloons left: one less for every wrong letter.",
         "Start with left = chances. Loop with for letter in guessed:, and take 1 off left when is_miss(word, letter). "
         "Return left after the loop.",
         "Guess wrong letters: a balloon pops for each one. Lose them all, and the game shows the word. Now press a "
         "wrong letter twice: two balloons pop! You’ll fix that next.",
         misses_left_checks),
    Step("add_guess", "step05_add_guess.py",
         "Add the letter to the guessed letters, unless it is there already.",
         "Check letter in guessed first. If it’s True, return guessed. If not, return guessed + [letter].",
         "Press a letter you tried before: the line under the board says so, and no balloon pops.",
         add_guess_checks),
    Step("letter_state", "step06_letter_state.py",
         "Tell a key whether its letter is 'unused', 'right' or 'wrong'.",
         "First return 'unused' if letter not in guessed. After that, the letter was guessed: return 'wrong' if "
         "is_miss(word, letter), and 'right' if not.",
         "Guess some letters: their keys turn green or get crossed out, and you can’t press them again.",
         letter_state_checks),
    Step("is_won", "step07_is_won.py",
         "Find out whether every letter of the word has been guessed.",
         "masked_word(word, guessed) has no BLANK in it once every letter is found. BLANK not in shown checks that.",
         "Find every letter of the word: you win! Then press Next word, or Enter. It’s BANANA again, every time. "
         "You’ll fix that next.",
         is_won_checks),
    Step("pick_word", "step08_pick_word.py",
         "Pick a random word, with its clue, from the list.",
         "int(random() * len(words)) is a whole number from 0 up to, but not including, len(words). Use it as the "
         "position: words[position].",
         "Press New word a few times: a different word every time, and the clue tells you what kind of thing it is.",
         pick_word_checks),
    Step("streak_after", "step09_streak_after.py",
         "Count the wins in a row, and keep the longest run as the best.",
         "current = streak.current + 1 if won else 0 picks one of two values. Then return Streak(current, ...), with "
         "max() for the best.",
         "Win a few words in a row: Streak goes up, and Best keeps your longest run, even after you close the game. "
         "Lose, or ask for a new word halfway, and Streak starts again from 0.",
         streak_after_checks),
]
