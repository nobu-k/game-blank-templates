"""Short lessons on the parts of Python the steps use, each with a quiz.

They are optional: the guide offers the ones that help with the step at hand
(uses.py finds them), and the list of games has a button for all of them.
tests/test_lessons.py runs every piece of code in here the way the
playground does, so the right answers are always right.
"""

from __future__ import annotations

import textwrap
from dataclasses import dataclass, field
from typing import Union


def _code(text: str) -> str:
    """Code written indented in this file, as it should show."""
    return textwrap.dedent(text).strip("\n")


@dataclass
class CodeQuestion:
    """Shows code and asks what it gives."""

    #: Code whose last line is the value to guess.
    code: str
    #: Answers to choose from, written the way Python writes values ('a',
    #: [1, 2], None), or playground.CRASH, "an error", for a crash. The right
    #: one comes first; the quiz mixes them up.
    choices: list[str]
    #: Why the right answer is right.
    why: str


@dataclass
class PickQuestion:
    """Shows a value and asks which code gives it."""

    target: str
    #: Pieces of code to choose from. The right one comes first.
    choices: list[str]
    why: str


Question = Union[CodeQuestion, PickQuestion]


@dataclass
class Lesson:
    id: str
    #: A short name, for the button that opens the lesson.
    label: str
    title: str
    #: The heading it comes under in the list of all lessons.
    group: str
    #: Paragraphs. Text in `backticks` shows as code.
    explain: list[str]
    #: Code to start the playground with.
    example: str
    questions: list[Question]
    #: What the lesson is about, as uses.features() finds it in a finished
    #: function: "ListComp", "len()", ".append()", "//" and so on.
    code: set[str] = field(default_factory=set)
    #: A pattern that finds it in a function's parameters,
    params: str = ""
    #: or in a step's hint. It should match code, such as "any(", and not
    #: the English word "any".
    hint: str = ""
    #: Lessons that help to know first.
    before: list[str] = field(default_factory=list)


CHOICES = "Functions and choices"
LISTS = "Lists"
RECORDS = "Tuples, dictionaries and records"
NUMBERS = "Numbers and text"

LESSONS: list[Lesson] = [
    Lesson(
        id="ifexp",
        label="a if test else b",
        title="Choosing in one line: a if test else b",
        group=CHOICES,
        explain=[
            "`a if test else b` gives a value: `a` when the test is true, `b` when it is false.",
            "Read it like a sentence: this if the test is true, else that. It fits anywhere a value goes, such as after `return` or `=`.",
        ],
        example=_code("""
            score = 12
            'win' if score >= 10 else 'try again'
        """),
        questions=[
            CodeQuestion(
                _code("""
                    lights = 0
                    'all off' if lights == 0 else 'keep going'
                """),
                ["'all off'", "'keep going'", "True"],
                "`lights == 0` is true, so you get the part before `if`.",
            ),
            CodeQuestion(
                _code("""
                    n = 3
                    'even' if n % 2 == 0 else 'odd'
                """),
                ["'odd'", "'even'", "1"],
                "`3 % 2` is 1, the remainder, so the test is false and you get the part after `else`.",
            ),
            CodeQuestion(
                _code("""
                    turn = 'X'
                    next_turn = 'O' if turn == 'X' else 'X'
                    next_turn
                """),
                ["'O'", "'X'", "False"],
                "Taking turns: after X comes O, and after O comes X.",
            ),
            CodeQuestion(
                _code("""
                    size = 1
                    (size - 2) ** 2 if size >= 2 else 0
                """),
                ["0", "1", "an error"],
                "1 is not 2 or more, so the test is false, and you get the value after `else`: 0.",
            ),
        ],
        code={"IfExp"},
        hint=r"[\w'\")\]] if [^,:;]+ else\b",
    ),
    Lesson(
        id="bools",
        label="and, or, not",
        title="True or False: comparing, and, or, not",
        group=CHOICES,
        explain=[
            "A comparison such as `3 < 5` or `a == b` gives `True` or `False`. Mind the two equals signs: `==` compares, while one `=` puts a value in a variable.",
            "`and` is True only when both sides are. `or` is True when at least one side is. `not` turns True into False, and False into True.",
            "Python can chain comparisons: `0 <= col < 5` means `0 <= col and col < 5`. That's handy to check that a number is on the board.",
        ],
        example=_code("""
            col = 3
            0 <= col < 5
        """),
        questions=[
            CodeQuestion(
                _code("""
                    a = 4
                    b = 7
                    a > 2 and b > 10
                """),
                ["False", "True", "7"],
                "`a > 2` is True, but `b > 10` is False, and `and` needs both.",
            ),
            CodeQuestion(
                _code("""
                    key = 'up'
                    key == 'w' or key == 'up'
                """),
                ["True", "False", "'up'"],
                "One of the two is enough for `or`, and `key == 'up'` is True.",
            ),
            CodeQuestion(
                _code("""
                    lit = False
                    not lit
                """),
                ["True", "False", "None"],
                "`not` turns False into True.",
            ),
            CodeQuestion(
                _code("""
                    col = 5
                    0 <= col < 5
                """),
                ["False", "True", "5"],
                "5 is not less than 5. On a board with 5 columns, they are numbered 0 to 4, so column 5 is off the board.",
            ),
            CodeQuestion(
                _code("""
                    x = 2
                    x == 3
                """),
                ["False", "3", "an error"],
                "`==` asks whether `x` is 3, and it isn't. It doesn't change `x`: only one `=` does that.",
            ),
        ],
        code={"a < b < c"},
        hint=r"\b(and|or) means\b|\bnot turns\b|\d <= \w+(\.\w+)? <|chain comparisons|True or False|\b(with|using) ==",
    ),
    Lesson(
        id="none",
        label="None and return",
        title="None and return: what a function gives back",
        group=CHOICES,
        explain=[
            "A function gives back what you `return`. One that ends without a `return` gives back `None`, Python's value for “nothing”.",
            "`print` only shows something on the screen: the function still gives back nothing. So when a check says your result is `None`, look for a missing `return`.",
            "`None` also stands for “nothing here”, such as no tile on an empty square. Check for it with `is None` or `is not None` before you use the value.",
        ],
        example=_code("""
            def double(n):
                return n * 2

            double(21)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    def triple(n):
                        n * 3

                    triple(4)
                """),
                ["None", "12", "4"],
                "The function works out `n * 3`, but doesn't `return` it, so it gives back `None`. Write `return n * 3`.",
            ),
            CodeQuestion(
                _code("""
                    def shout(word):
                        print(word.upper())

                    result = shout('hi')
                    result
                """),
                ["None", "'HI'", "'hi'"],
                "`print` shows HI on the screen, but only `return` gives something back. So `result` is `None`.",
            ),
            CodeQuestion(
                _code("""
                    def find(items, wanted):
                        for item in items:
                            if item == wanted:
                                return item
                        return None

                    find(['a', 'b'], 'c')
                """),
                ["None", "'c'", "an error"],
                "No item is `'c'`, so the loop ends and the `return None` after it runs.",
            ),
            CodeQuestion(
                _code("""
                    tile = None
                    tile is None
                """),
                ["True", "False", "None"],
                "`tile` holds nothing, so `tile is None` is True.",
            ),
            CodeQuestion(
                _code("""
                    tile = None
                    tile.color
                """),
                ["an error", "None", "'color'"],
                "There's nothing in `tile` to read a color from, so Python stops with an error. Check `if tile is not None:` first.",
            ),
        ],
        code={"is", "is not", "return None"},
        hint=r"\breturn None\b|\bis (not )?None\b",
    ),
    Lesson(
        id="lambda",
        label="lambda",
        title="lambda: a small function in one line",
        group=CHOICES,
        explain=[
            "`lambda n: n * 2` is a function written the short way, without `def` and without a name. It takes one value, calls it `n`, and gives back `n * 2`.",
            "`lambda: 0.5` takes nothing and always gives back 0.5. The checks hand ones like that to your functions as a pretend `random`, so they know which number your function gets.",
            "You can keep a lambda in a variable and call it like any other function, or hand it to a function that calls it for you.",
        ],
        example=_code("""
            double = lambda n: n * 2
            double(21)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    add = lambda a, b: a + b
                    add(2, 3)
                """),
                ["5", "'23'", "None"],
                "`add` takes two values and gives back their sum.",
            ),
            CodeQuestion(
                _code("""
                    random = lambda: 0.5
                    random() * 10
                """),
                ["5.0", "0.5", "10"],
                "This `random` always gives 0.5, and 0.5 times 10 is 5.0.",
            ),
            CodeQuestion(
                _code("""
                    shout = lambda word: word + '!'
                    shout('hi')
                """),
                ["'hi!'", "'hi'", "'!'"],
                "`+` on two pieces of text puts them together.",
            ),
            CodeQuestion(
                _code("""
                    def twice(f, x):
                        return f(f(x))

                    twice(lambda n: n + 3, 10)
                """),
                ["16", "13", "an error"],
                "`twice` calls the function on 10, which gives 13, and then on 13, which gives 16.",
            ),
        ],
        code={"Lambda"},
        params=r"\bCallable\b",
        hint=r"\blambda\b",
    ),
    Lesson(
        id="recursion",
        label="Recursion",
        title="Recursion: a function that calls itself",
        group=CHOICES,
        explain=[
            "A function may call itself to do a smaller part of the same job. Each call waits until the one it made gives back its answer.",
            "It needs a case where it stops without calling itself, such as an empty list or a 0. Without one, it never stops, and Python gives up with a RecursionError.",
            "A flood fill works like that: visit a square, then visit each of its neighbors in the same way, and skip the squares you have seen already.",
        ],
        example=_code("""
            def countdown(n):
                if n == 0:
                    return ['go!']
                return [n] + countdown(n - 1)

            countdown(3)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    def total(numbers):
                        if len(numbers) == 0:
                            return 0
                        return numbers[0] + total(numbers[1:])

                    total([4, 5, 6])
                """),
                ["15", "4", "an error"],
                "It's 4 + total([5, 6]), which is 5 + total([6]), which is 6 + total([]), and that is 0. All together: 15.",
            ),
            CodeQuestion(
                _code("""
                    def halvings(n):
                        if n <= 1:
                            return 0
                        return 1 + halvings(n // 2)

                    halvings(8)
                """),
                ["3", "8", "4"],
                "8 becomes 4, then 2, then 1, where it stops: three halvings.",
            ),
            CodeQuestion(
                _code("""
                    def forever(n):
                        return forever(n + 1)

                    forever(0)
                """),
                ["an error", "0", "None"],
                "There's no case where it stops, so it calls itself again and again, until Python stops it with a RecursionError.",
            ),
            CodeQuestion(
                _code("""
                    seen = []

                    def visit(n):
                        if n > 3 or n in seen:
                            return
                        seen.append(n)
                        visit(n + 1)
                        visit(n + 2)

                    visit(1)
                    seen
                """),
                ["[1, 2, 3]", "[1, 2, 3, 3]", "[1, 2, 3, 4, 5]"],
                "Each number goes in once: `n in seen` stops a second visit, and `n > 3` stops at the edge. That's how a flood fill visits every square only once.",
            ),
        ],
        code={"recursion"},
        hint=r"RecursionError|calls itself",
    ),
    Lesson(
        id="index",
        label="[index] and len",
        title="Reading a list: [index] and len",
        group=LISTS,
        explain=[
            "A list keeps values in order. `items[0]` is the first one, `items[1]` the second, and so on: counting starts at 0.",
            "`len(items)` is how many there are, so the last one is `items[len(items) - 1]`, or simply `items[-1]`: negative numbers count from the end. Reading past the end is an error.",
            "A grid is a list of lists. `grid[row]` is a whole row, and `grid[row][col]` is one square in it.",
        ],
        example=_code("""
            colors = ['red', 'green', 'blue']
            colors[0]
        """),
        questions=[
            CodeQuestion(
                _code("""
                    colors = ['red', 'green', 'blue']
                    colors[1]
                """),
                ["'green'", "'red'", "'blue'"],
                "Counting starts at 0, so `[1]` is the second one.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'green', 'blue']
                    len(colors)
                """),
                ["3", "2", "'blue'"],
                "There are three colors. The last one is at 2, one less than the length.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'green', 'blue']
                    colors[3]
                """),
                ["an error", "'blue'", "None"],
                "The last color is `colors[2]`. There is nothing at 3, so Python stops with an IndexError.",
            ),
            CodeQuestion(
                _code("""
                    grid = [[1, 2, 3], [4, 5, 6]]
                    grid[1][0]
                """),
                ["4", "2", "[4, 5, 6]"],
                "`grid[1]` is the second row, `[4, 5, 6]`, and `[0]` is its first number.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'green', 'blue']
                    colors[-1]
                """),
                ["'blue'", "'red'", "an error"],
                "`[-1]` counts from the end: it's the last one.",
            ),
        ],
        code={"len()", "[-1]", "[i][j]"},
        hint=r"\blen\(|\w\[-?\w+\](\[\w+\])?",
    ),
    Lesson(
        id="loops",
        label="for and while",
        title="Loops: do something again and again",
        group=LISTS,
        explain=[
            "`for item in items:` runs the indented lines under it once for every item in the list, with `item` set to each one in turn.",
            "`while test:` runs them again and again, for as long as the test is true.",
            "`return` inside a loop stops the loop and the whole function at once. `break` stops just the loop, and `continue` goes straight on to the next item.",
        ],
        example=_code("""
            total = 0
            for n in [5, 10, 20]:
                total += n
            total
        """),
        questions=[
            CodeQuestion(
                _code("""
                    count = 0
                    for word in ['hi', 'yo', 'hey']:
                        if len(word) == 2:
                            count += 1
                    count
                """),
                ["2", "3", "1"],
                "`hi` and `yo` have two letters; `hey` has three.",
            ),
            CodeQuestion(
                _code("""
                    n = 1
                    while n < 20:
                        n = n * 2
                    n
                """),
                ["32", "16", "20"],
                "`n` doubles: 2, 4, 8, 16, 32. At 32 the test `n < 20` is false, so the loop stops.",
            ),
            CodeQuestion(
                _code("""
                    def has_even(numbers):
                        for n in numbers:
                            if n % 2 == 0:
                                return True
                        return False

                    has_even([3, 5, 8, 9])
                """),
                ["True", "False", "8"],
                "At 8 the function returns True straight away. It doesn't even look at 9.",
            ),
            CodeQuestion(
                _code("""
                    text = ''
                    for letter in 'abc':
                        text = letter + text
                    text
                """),
                ["'cba'", "'abc'", "'c'"],
                "A `for` loop goes through text letter by letter, and each letter goes in front: a, then ba, then cba.",
            ),
            CodeQuestion(
                _code("""
                    found = []
                    for n in [1, 2, 3, 4]:
                        if n == 3:
                            break
                        found.append(n)
                    found
                """),
                ["[1, 2]", "[1, 2, 4]", "[1, 2, 3]"],
                "`break` stops the loop at 3, so 3 and 4 never go in.",
            ),
        ],
        code={"For", "While"},
        hint=r"\bfor \w+(, \w+)? in [^\]]*:|\bwhile [\w(]",
    ),
    Lesson(
        id="range",
        label="range",
        title="range: count from here to there",
        group=LISTS,
        before=["loops"],
        explain=[
            "`range(4)` counts 0, 1, 2, 3: it starts at 0 and stops just before 4. So `for i in range(4):` runs four times.",
            "`range(1, 7)` starts at 1 and stops before 7. A third number is the step: `range(10, 0, -2)` counts 10, 8, 6, 4, 2.",
            "`range(len(items))` counts every position in a list. To see what a range counts, make it a list: `list(range(3))` is `[0, 1, 2]`.",
        ],
        example="list(range(5))",
        questions=[
            CodeQuestion(
                "list(range(3))",
                ["[0, 1, 2]", "[1, 2, 3]", "[0, 1, 2, 3]"],
                "It starts at 0 and stops just before 3.",
            ),
            CodeQuestion(
                "list(range(2, 6))",
                ["[2, 3, 4, 5]", "[2, 3, 4, 5, 6]", "[3, 4, 5]"],
                "From 2, and up to just before 6.",
            ),
            CodeQuestion(
                "list(range(3, 0, -1))",
                ["[3, 2, 1]", "[3, 2, 1, 0]", "[]"],
                "With a step of -1 it counts down, and it still stops before the end: 0 isn't in it.",
            ),
            CodeQuestion(
                _code("""
                    total = 0
                    for i in range(4):
                        total += i
                    total
                """),
                ["6", "10", "4"],
                "`i` is 0, 1, 2 and 3, and 0 + 1 + 2 + 3 is 6.",
            ),
            PickQuestion(
                "[0, 1, 2]",
                ["list(range(len(['a', 'b', 'c'])))", "list(range(1, len(['a', 'b', 'c'])))", "['a', 'b', 'c']"],
                "The list has three letters, so `range(len(...))` counts their positions: 0, 1 and 2.",
            ),
        ],
        code={"range()"},
        hint=r"\brange\(",
    ),
    Lesson(
        id="append",
        label="append and pop",
        title="append and pop: add to the end, take from the end",
        group=LISTS,
        explain=[
            "`items.append(x)` puts `x` at the end of the list. It changes that list, instead of making a new one.",
            "`items.pop()` takes the last item off the list and gives it to you. `items.extend(more)` adds every item of another list.",
            "Careful: `append` gives back `None`, not the list. Use the list itself afterwards.",
        ],
        example=_code("""
            stack = ['a', 'b']
            stack.append('c')
            stack
        """),
        questions=[
            CodeQuestion(
                _code("""
                    path = [1, 2]
                    path.append(3)
                    path.append(4)
                    path
                """),
                ["[1, 2, 3, 4]", "[4, 3, 1, 2]", "[1, 2]"],
                "Each `append` adds to the end, and `path` keeps the changes.",
            ),
            CodeQuestion(
                _code("""
                    path = [1, 2]
                    path.append(3)
                """),
                ["None", "[1, 2, 3]", "3"],
                "`append` changes `path` and gives back nothing, `None`. So `path = path.append(3)` would lose your list!",
            ),
            CodeQuestion(
                _code("""
                    stack = ['a', 'b', 'c']
                    stack.pop()
                """),
                ["'c'", "'a'", "['a', 'b']"],
                "`pop` gives you the last item.",
            ),
            CodeQuestion(
                _code("""
                    stack = ['a', 'b', 'c']
                    stack.pop()
                    stack
                """),
                ["['a', 'b']", "['a', 'b', 'c']", "['b', 'c']"],
                "The last item is gone from `stack` itself.",
            ),
            CodeQuestion(
                _code("""
                    moves = [1]
                    moves.append([2, 3])
                    moves
                """),
                ["[1, [2, 3]]", "[1, 2, 3]", "an error"],
                "`append` adds one item, and here that item is a whole list. `moves.extend([2, 3])` would add 2 and 3 one by one.",
            ),
        ],
        code={".append()", ".pop()", ".extend()", ".insert()"},
        hint=r"\.(append|pop|extend)\(",
    ),
    Lesson(
        id="comprehension",
        label="List comprehensions",
        title="List comprehensions: a new list in one line",
        group=LISTS,
        before=["loops"],
        explain=[
            "`[n * 10 for n in numbers]` makes a new list. For every `n` in `numbers`, it works out `n * 10`, and puts the answer in the new list.",
            "An `if` at the end keeps only some of the items: `[n for n in numbers if n > 3]` leaves out the others. The old list stays as it was.",
            "Inside a call such as `sum(len(w) for w in words)`, you can leave out the square brackets. It works the same way, and hands the values straight to the function.",
        ],
        example=_code("""
            prices = [3, 5, 8]
            [p * 2 for p in prices]
        """),
        questions=[
            CodeQuestion(
                _code("""
                    numbers = [1, 2, 3]
                    [n + 10 for n in numbers]
                """),
                ["[11, 12, 13]", "[1, 2, 3, 10]", "36"],
                "Every number gets 10 added, and the answers go in a new list.",
            ),
            CodeQuestion(
                _code("""
                    words = ['cat', 'horse']
                    [len(w) for w in words]
                """),
                ["[3, 5]", "2", "['cat', 'horse']"],
                "Each word turns into its length. Two words in, two numbers out.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [5, 2, 8, 1]
                    [n for n in numbers if n < 5]
                """),
                ["[2, 1]", "[5, 8]", "[1, 2]"],
                "2 and 1 are less than 5, and they stay in the order they were in.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [4, 7, 1]
                    [n > 3 for n in numbers]
                """),
                ["[True, True, False]", "[4, 7]", "True"],
                "Every place gets the answer to `n > 3`, True or False. To keep only some of the items, put an `if` at the end.",
            ),
            PickQuestion(
                "[2, 4]",
                ["[n for n in [1, 2, 3, 4] if n % 2 == 0]", "[n * 2 for n in [1, 2, 3, 4]]", "[n for n in [1, 2, 3, 4] if n > 1]"],
                "The even numbers are the ones with nothing left over after dividing by 2. Without an `if`, all four places stay.",
            ),
        ],
        code={"ListComp", "GeneratorExp"},
        hint=r"\[[^\]]* for [\w, ]+ in |\(\S[^()]* for \w+ in ",
    ),
    Lesson(
        id="in",
        label="in, count, index",
        title="in: is it in the list?",
        group=LISTS,
        explain=[
            "`x in items` is True when `x` is in the list, and `x not in items` is True when it isn't. It works on text too: `'a' in 'cat'` is True.",
            "`items.count(x)` says how many times `x` is in the list. `items.index(x)` gives the position of the first one, and is an error when there is none.",
            "They all compare with `==`, so they find anything equal to `x`, such as a Cell with the same col and row.",
        ],
        example=_code("""
            fruit = ['apple', 'pear']
            'pear' in fruit
        """),
        questions=[
            CodeQuestion(
                _code("""
                    colors = ['red', 'blue']
                    'green' in colors
                """),
                ["False", "True", "None"],
                "There's no green in the list.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'blue']
                    'green' not in colors
                """),
                ["True", "False", "'green'"],
                "Green isn't in the list, so `not in` gives True.",
            ),
            CodeQuestion(
                _code("""
                    board = ['X', None, 'O', 'X']
                    board.count('X')
                """),
                ["2", "1", "4"],
                "Two of the squares hold an X.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'blue']
                    colors.index('blue')
                """),
                ["1", "2", "True"],
                "Positions start at 0: red is at 0, blue at 1.",
            ),
            CodeQuestion(
                _code("""
                    colors = ['red', 'blue']
                    colors.index('green')
                """),
                ["an error", "-1", "None"],
                "`index` can't find green, so Python stops with a ValueError. Check with `in` first.",
            ),
        ],
        code={"in", "not in", ".count()", ".index()"},
        hint=r"\bnot in\b|\.(count|index)\(|\b\w+ in \w+(\(\w*\))? (is|tells)\b",
    ),
    Lesson(
        id="anyall",
        label="any and all",
        title="any and all: ask about every item",
        group=LISTS,
        before=["comprehension"],
        explain=[
            "`any(...)` gives True if at least one of the values in it is true. `all(...)` gives True only if every single one is.",
            "Mostly you hand them a test for each item, written like a list comprehension without the square brackets: `any(n > 8 for n in scores)`.",
            "On an empty list, `any` is False and `all` is True, because no item fails the test.",
        ],
        example=_code("""
            lights = [False, True, False]
            any(lights)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    scores = [3, 9, 4]
                    any(s > 8 for s in scores)
                """),
                ["True", "False", "9"],
                "9 is more than 8, and one is enough for `any`.",
            ),
            CodeQuestion(
                _code("""
                    scores = [3, 9, 4]
                    all(s > 3 for s in scores)
                """),
                ["False", "True", "[9, 4]"],
                "3 is not more than 3, so not every score passes.",
            ),
            CodeQuestion(
                _code("""
                    lights = [False, False]
                    all(not on for on in lights)
                """),
                ["True", "False", "[True, True]"],
                "`not on` is True for a light that is off, and every light is off.",
            ),
            CodeQuestion(
                _code("""
                    empty = []
                    all(n > 100 for n in empty)
                """),
                ["True", "False", "None"],
                "No item fails the test, so `all` is True. Check for an empty list yourself when that matters.",
            ),
        ],
        code={"any()", "all()"},
        hint=r"\b(any|all)\(",
    ),
    Lesson(
        id="summinmax",
        label="sum, min, max",
        title="sum, min and max: add up, smallest, biggest",
        group=LISTS,
        explain=[
            "`sum(numbers)` adds up a list of numbers. `max(a, b)` gives the bigger of two numbers, and `min(a, b)` the smaller. Both also take a whole list: `max(scores)`.",
            "Together, they keep a number inside a range: `max(0, min(x, 9))` is `x`, but never below 0 or above 9.",
            "`min` and `max` of an empty list are an error, because there's nothing to pick. `sum([])` is 0.",
        ],
        example="max(3, 11, 7)",
        questions=[
            CodeQuestion(
                "min(8, 2, 5)",
                ["2", "8", "[2]"],
                "2 is the smallest.",
            ),
            CodeQuestion(
                _code("""
                    scores = [12, 40, 7]
                    sum(scores)
                """),
                ["59", "40", "3"],
                "12 + 40 + 7 is 59.",
            ),
            CodeQuestion(
                _code("""
                    x = 14
                    max(0, min(x, 9))
                """),
                ["9", "14", "0"],
                "`min(14, 9)` is 9, and `max(0, 9)` is 9: 14 is too big, so you get the top of the range.",
            ),
            CodeQuestion(
                _code("""
                    x = -3
                    max(0, min(x, 9))
                """),
                ["0", "-3", "9"],
                "`min(-3, 9)` is -3, and `max(0, -3)` is 0: the bottom of the range.",
            ),
            CodeQuestion(
                _code("""
                    words = ['hi', 'hello', 'hey']
                    sum(len(w) for w in words)
                """),
                ["10", "3", "'hihellohey'"],
                "The words have 2, 5 and 3 letters, and `sum` adds those up.",
            ),
        ],
        code={"sum()", "min()", "max()"},
        hint=r"\b(sum|min|max)\(",
    ),
    Lesson(
        id="enumerate",
        label="enumerate and zip",
        title="enumerate and zip: two things at a time",
        group=LISTS,
        before=["loops", "tuples"],
        explain=[
            "`for index, item in enumerate(items):` goes through a list and counts as well: `index` is 0 for the first item, 1 for the next, and so on.",
            "`zip(a, b)` pairs up two lists: the first of each, then the second of each, and so on. It stops at the end of the shorter one.",
            "Both give pairs, so you name both parts after `for`.",
        ],
        example=_code("""
            for index, color in enumerate(['red', 'blue']):
                print(index, color)
        """),
        questions=[
            CodeQuestion(
                "list(enumerate(['a', 'b']))",
                ["[(0, 'a'), (1, 'b')]", "[(1, 'a'), (2, 'b')]", "['a', 'b']"],
                "`enumerate` pairs each item with its position, counting from 0.",
            ),
            CodeQuestion(
                _code("""
                    found = []
                    for index, letter in enumerate(['x', 'y', 'z']):
                        if letter == 'z':
                            found.append(index)
                    found
                """),
                ["[2]", "[3]", "['z']"],
                "z is the third letter, at position 2.",
            ),
            CodeQuestion(
                _code("""
                    code = [1, 2, 3]
                    guess = [1, 3, 3]
                    [a == b for a, b in zip(code, guess)]
                """),
                ["[True, False, True]", "[1, 3]", "False"],
                "`zip` pairs 1 with 1, 2 with 3, and 3 with 3, and each pair is compared.",
            ),
            CodeQuestion(
                "list(zip([1, 2, 3], ['a', 'b']))",
                ["[(1, 'a'), (2, 'b')]", "[(1, 'a'), (2, 'b'), (3, None)]", "an error"],
                "It stops at the end of the shorter list, so 3 has no partner and is left out.",
            ),
        ],
        code={"enumerate()", "zip()"},
        hint=r"\b(enumerate|zip)\(",
    ),
    Lesson(
        id="slices",
        label="Slices [a:b]",
        title="Slices: copy part of a list",
        group=LISTS,
        before=["index"],
        explain=[
            "`items[start:end]` gives a new list with the items from position `start` up to, but not including, `end`. The old list doesn't change.",
            "Leave out a number to go all the way: `items[1:]` is everything but the first item, and `items[:2]` the first two. Negative numbers count from the end: `items[:-1]` is everything but the last.",
            "A slice past the end is no error, unlike `items[9]`: you just get fewer items, or an empty list.",
        ],
        example=_code("""
            letters = ['a', 'b', 'c', 'd']
            letters[1:3]
        """),
        questions=[
            CodeQuestion(
                _code("""
                    numbers = [10, 20, 30, 40]
                    numbers[2:]
                """),
                ["[30, 40]", "[10, 20]", "[20, 30, 40]"],
                "From position 2 to the end. Position 2 is the third item: 30.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [10, 20, 30, 40]
                    numbers[:-1]
                """),
                ["[10, 20, 30]", "[40]", "[20, 30, 40]"],
                "Everything but the last one.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [10, 20, 30, 40]
                    numbers[1:2]
                """),
                ["[20]", "[20, 30]", "20"],
                "From 1 up to, but not including, 2: one item, still in a list.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [10, 20, 30]
                    numbers[1:]
                    numbers
                """),
                ["[10, 20, 30]", "[20, 30]", "[10]"],
                "A slice makes a copy, and leaves `numbers` as it was.",
            ),
            CodeQuestion(
                "[][:-1]",
                ["[]", "an error", "None"],
                "There's nothing to cut, but a slice never fails: you get an empty list.",
            ),
        ],
        code={"[a:b]"},
        hint=r"\[[^\]\s]*:[^\]]*\]",
    ),
    Lesson(
        id="copies",
        label="Copies",
        title="Copies: change a new list, not the old one",
        group=LISTS,
        before=["append"],
        explain=[
            "`b = a` doesn't copy a list. It gives the same list a second name, so a change through `b` shows in `a` too.",
            "`list(a)` makes a copy that you can change on its own. `a + [4]` and `[*a, 4]` make a new list with a 4 at the end, and leave `a` as it was. `[0] * 3` is `[0, 0, 0]`.",
            "For a grid, copy every row: `[list(row) for row in grid]`. The functions in these games give back new lists and leave the old ones alone, so that Undo and Restart can go back to them.",
        ],
        example=_code("""
            a = [1, 2, 3]
            b = list(a)
            b.append(4)
            a
        """),
        questions=[
            CodeQuestion(
                _code("""
                    a = [1, 2, 3]
                    b = a
                    b.append(4)
                    a
                """),
                ["[1, 2, 3, 4]", "[1, 2, 3]", "[4]"],
                "`b = a` makes no copy: `a` and `b` are two names for the same list.",
            ),
            CodeQuestion(
                _code("""
                    a = [1, 2, 3]
                    b = list(a)
                    b.append(4)
                    a
                """),
                ["[1, 2, 3]", "[1, 2, 3, 4]", "None"],
                "`list(a)` is a copy, and only the copy got the 4.",
            ),
            CodeQuestion(
                _code("""
                    guess = [3, 1]
                    guess + [5]
                """),
                ["[3, 1, 5]", "[8, 6]", "[3, 1, [5]]"],
                "`+` joins two lists into a new one.",
            ),
            CodeQuestion(
                "[None] * 3",
                ["[None, None, None]", "[None]", "an error"],
                "`*` repeats what's in the list: three times `None`.",
            ),
            CodeQuestion(
                _code("""
                    snake = ['b', 'c']
                    ['a', *snake]
                """),
                ["['a', 'b', 'c']", "['a', ['b', 'c']]", "['b', 'c', 'a']"],
                "The `*` puts the items of `snake` into the new list one by one, after `'a'`.",
            ),
        ],
        code={"list()", "Starred", "[x] * n", "list + list"},
        hint=r"\blist\(\w|\[\w*\] \* |\+ \[|\[\*|, \*\w+\]",
    ),
    Lesson(
        id="sorted",
        label="sorted and reversed",
        title="sorted and reversed: in order, or back to front",
        group=LISTS,
        explain=[
            "`sorted(items)` gives a new list with the same items in order, smallest first. `reversed(items)` goes through them back to front, and `list(reversed(items))` makes that a list.",
            "`items.sort()` and `items.reverse()` change the list itself instead, and give back `None`.",
            "Text goes in the order of a dictionary, so `'apple'` comes before `'banana'`. `sorted(items, reverse=True)` puts the biggest first.",
        ],
        example=_code("""
            numbers = [3, 1, 2]
            sorted(numbers)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    numbers = [10, 9, 1]
                    sorted(numbers)
                """),
                ["[1, 9, 10]", "[10, 9, 1]", "[1, 10, 9]"],
                "Smallest first.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [10, 9, 1]
                    sorted(numbers)
                    numbers
                """),
                ["[10, 9, 1]", "[1, 9, 10]", "None"],
                "`sorted` makes a new list and leaves `numbers` alone. To use the new one, keep it: `in_order = sorted(numbers)`.",
            ),
            CodeQuestion(
                _code("""
                    numbers = [3, 1, 2]
                    numbers.sort()
                """),
                ["None", "[1, 2, 3]", "[3, 1, 2]"],
                "`sort` puts `numbers` itself in order, and gives back nothing.",
            ),
            CodeQuestion(
                "list(reversed(['a', 'b', 'c']))",
                ["['c', 'b', 'a']", "['a', 'b', 'c']", "['c']"],
                "Back to front.",
            ),
            CodeQuestion(
                "sorted(['pear', 'apple', 'fig'])",
                ["['apple', 'fig', 'pear']", "['fig', 'pear', 'apple']", "['pear', 'apple', 'fig']"],
                "As in a dictionary: a, then f, then p. The shortest word doesn't come first.",
            ),
        ],
        code={"sorted()", "reversed()", ".sort()", ".reverse()"},
        hint=r"\b(sorted|reversed)\(|\.(sort|reverse)\(",
    ),
    Lesson(
        id="tuples",
        label="Tuples and unpacking",
        title="Tuples and unpacking: several values at once",
        group=RECORDS,
        explain=[
            "A tuple is like a list in round brackets: `(3, 5)`. You can read it with `[0]` and `[1]`, but you can't change it.",
            "Unpacking gives each part a name at once: `col, row = cell` puts the first part in `col` and the second in `row`. It works in a `for` too: `for col, row in cells:`.",
            "A function can give back two values as a tuple, with `return a, b`. And `a, b = b, a` swaps two variables in one line.",
        ],
        example=_code("""
            cell = (3, 5)
            col, row = cell
            col + row
        """),
        questions=[
            CodeQuestion(
                _code("""
                    point = (4, 7)
                    point[1]
                """),
                ["7", "4", "(4, 7)"],
                "Like a list, a tuple counts from 0, so `[1]` is the second part.",
            ),
            CodeQuestion(
                _code("""
                    col, row = (2, 9)
                    row
                """),
                ["9", "2", "(2, 9)"],
                "The names go with the parts in order, so `row` gets the second one.",
            ),
            CodeQuestion(
                _code("""
                    a = 1
                    b = 2
                    a, b = b, a
                    (a, b)
                """),
                ["(2, 1)", "(1, 2)", "(2, 2)"],
                "Python works out the right side first, `(2, 1)`, and then unpacks it into `a` and `b`: they swap.",
            ),
            CodeQuestion(
                _code("""
                    def split(n):
                        return n // 10, n % 10

                    split(42)
                """),
                ["(4, 2)", "42", "[4, 2]"],
                "Two values after `return` come back together, as one tuple.",
            ),
            CodeQuestion(
                _code("""
                    point = (4, 7)
                    point[0] = 5
                    point
                """),
                ["an error", "(5, 7)", "(4, 7)"],
                "A tuple can't be changed, so Python stops with a TypeError. Make a new one instead: `(5, point[1])`.",
            ),
        ],
        code={"a, b ="},
        hint=r"\b\w+, \w+(, \w+)? = |\bfor \w+, \w+ in\b",
    ),
    Lesson(
        id="dicts",
        label="Dictionaries",
        title="Dictionaries: look things up by name",
        group=RECORDS,
        explain=[
            "A dictionary keeps values under keys: `{'red': 3, 'blue': 5}`. If that is `points`, `points['red']` looks up the value for `'red'`: 3.",
            "`points['red'] = 4` changes it, or adds the key if it isn't there yet. `points['red'] += 1` adds one to it.",
            "Looking up a key that isn't there is an error. `points.get('green', 0)` gives 0 instead.",
        ],
        example=_code("""
            opposite = {'up': 'down', 'left': 'right'}
            opposite['up']
        """),
        questions=[
            CodeQuestion(
                _code("""
                    points = {'red': 3, 'blue': 5}
                    points['blue']
                """),
                ["5", "3", "'blue'"],
                "The value kept under `'blue'` is 5.",
            ),
            CodeQuestion(
                _code("""
                    counts = {'X': 0, 'O': 0}
                    counts['X'] += 1
                    counts['X'] += 1
                    counts
                """),
                ["{'X': 2, 'O': 0}", "{'X': 1, 'O': 0}", "{'X': 0, 'O': 0}"],
                "Each `+= 1` adds one to the count for `'X'`.",
            ),
            CodeQuestion(
                _code("""
                    points = {'red': 3}
                    points['green']
                """),
                ["an error", "0", "None"],
                "There's no `'green'` in it, so Python stops with a KeyError.",
            ),
            CodeQuestion(
                _code("""
                    sheet = {'ones': 3}
                    sheet.get('twos', 0)
                """),
                ["0", "an error", "'twos'"],
                "`get` falls back on 0, because `'twos'` isn't there.",
            ),
        ],
        code={"Dict", "DictComp", ".get()", ".items()", ".keys()", ".values()"},
        hint=r"\{\s*['\"]\w+['\"]\s*:|\.get\(|\[\w+\] \+= 1",
    ),
    Lesson(
        id="records",
        label="Cell(...) and replace",
        title="Records: Cell(col=1, row=2) and replace",
        group=RECORDS,
        explain=[
            "The games keep things such as a cell or a ball in records: `Cell(col=1, row=2)`. Read a part with a dot: if that is `cell`, `cell.row` is 2.",
            "Most records in the games are frozen, so they can't be changed. `replace(ball, x=5)` gives a copy of `ball` with a new `x`, and everything else the same.",
            "`==` compares the parts, so two Cells with the same col and row are equal. In the code below, `@dataclass(frozen=True)` makes a kind of record, as in the games' model.py.",
        ],
        example=_code("""
            from dataclasses import dataclass, replace

            @dataclass(frozen=True)
            class Ball:
                x: int
                y: int

            ball = Ball(x=1, y=2)
            replace(ball, x=5)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    from dataclasses import dataclass

                    @dataclass(frozen=True)
                    class Cell:
                        col: int
                        row: int

                    cell = Cell(col=3, row=1)
                    cell.row
                """),
                ["1", "3", "Cell(col=3, row=1)"],
                "`.row` reads the part called `row`.",
            ),
            CodeQuestion(
                _code("""
                    from dataclasses import dataclass, replace

                    @dataclass(frozen=True)
                    class Ball:
                        x: int
                        y: int

                    ball = Ball(x=1, y=2)
                    replace(ball, y=8)
                """),
                ["Ball(x=1, y=8)", "Ball(x=1, y=2)", "8"],
                "A copy of `ball` with a new `y`. The `x` stays as it was.",
            ),
            CodeQuestion(
                _code("""
                    from dataclasses import dataclass, replace

                    @dataclass(frozen=True)
                    class Ball:
                        x: int
                        y: int

                    ball = Ball(x=1, y=2)
                    moved = replace(ball, x=5)
                    ball.x
                """),
                ["1", "5", "None"],
                "`moved` is a copy. `ball` keeps its old `x`.",
            ),
            CodeQuestion(
                _code("""
                    from dataclasses import dataclass

                    @dataclass(frozen=True)
                    class Cell:
                        col: int
                        row: int

                    Cell(1, 2) == Cell(col=1, row=2)
                """),
                ["True", "False", "an error"],
                "Both have col 1 and row 2, and `==` compares the parts. The names, `col=` and `row=`, are optional.",
            ),
            CodeQuestion(
                _code("""
                    from dataclasses import dataclass

                    @dataclass(frozen=True)
                    class Cell:
                        col: int
                        row: int

                    cell = Cell(col=3, row=1)
                    cell.row = 5
                    cell
                """),
                ["an error", "Cell(col=3, row=5)", "Cell(col=3, row=1)"],
                "A frozen record can't be changed: Python stops with an error. `replace(cell, row=5)` gives a changed copy instead.",
            ),
        ],
        code={"replace()", "Record(name=)"},
        hint=r"\breplace\(|\b[A-Z]\w*\(\w+=",
    ),
    Lesson(
        id="division",
        label="//, % and **",
        title="//, % and **: dividing and powers",
        group=NUMBERS,
        explain=[
            "`/` divides, and gives a number with a decimal point: `7 / 2` is `3.5`. `//` divides and rounds down to a whole number: `7 // 2` is 3.",
            "`%` gives the remainder: `7 % 3` is 1, because 7 is 3 + 3 + 1. It tells even numbers apart (`n % 2 == 0`), and it goes round in a circle: `(i + 1) % 4` counts 1, 2, 3, 0, 1, 2, …",
            "`a ** b` multiplies a by itself b times: `2 ** 3` is 2 × 2 × 2, which is 8.",
        ],
        example="17 // 5",
        questions=[
            CodeQuestion(
                "10 % 4",
                ["2", "2.5", "6"],
                "10 is 4 + 4 + 2, so 2 is left over.",
            ),
            CodeQuestion(
                "7 // 2",
                ["3", "3.5", "4"],
                "7 / 2 is 3.5, and `//` rounds it down to 3.",
            ),
            CodeQuestion(
                "8 / 2",
                ["4.0", "4", "16"],
                "`/` always gives a number with a decimal point, even when it comes out even.",
            ),
            CodeQuestion(
                _code("""
                    players = 4
                    turn = 3
                    (turn + 1) % players
                """),
                ["0", "4", "1"],
                "The players are 0, 1, 2 and 3. After the last one, it's player 0's turn again.",
            ),
            CodeQuestion(
                _code("""
                    size = 5
                    (size - 2) ** 2
                """),
                ["9", "6", "1"],
                "5 - 2 is 3, and 3 ** 2 is 9. Without the brackets, `**` would go first: 5 - 4 is 1.",
            ),
        ],
        code={"//", "%", "**", "/"},
        hint=r"\s(//|%|\*\*)\s|\w / \w",
    ),
    Lesson(
        id="rounding",
        label="int, round, abs",
        title="int, round, abs and math: whole numbers and distances",
        group=NUMBERS,
        explain=[
            "`int(x)` drops everything after the decimal point: `int(3.9)` is 3. For numbers below zero, that's rounding up, towards 0. `math.floor(x)` always rounds down.",
            "`round(x)` rounds to the nearest whole number. Exactly halfway, Python picks the even one: `round(2.5)` is 2, but `round(3.5)` is 4.",
            "`abs(x)` drops the minus sign, so `abs(a - b)` is how far apart two numbers are, whichever is bigger. `math.sqrt(x)` is the square root: the number that, times itself, gives `x`.",
        ],
        example="int(7.8)",
        questions=[
            CodeQuestion(
                "int(4.99)",
                ["4", "5", "4.99"],
                "`int` drops the part after the decimal point, however close it is to 5.",
            ),
            CodeQuestion(
                "abs(3 - 8)",
                ["5", "-5", "11"],
                "3 - 8 is -5, and `abs` drops the minus: 3 and 8 are 5 apart.",
            ),
            CodeQuestion(
                "round(2.5)",
                ["2", "3", "2.5"],
                "Exactly halfway, Python rounds to the even number, 2. `round(2.6)` would give 3.",
            ),
            CodeQuestion(
                _code("""
                    import math
                    math.floor(-1.5)
                """),
                ["-2", "-1", "1.5"],
                "Down means towards smaller numbers, and -2 is smaller than -1.5. `int(-1.5)` would give -1.",
            ),
            CodeQuestion(
                _code("""
                    import math
                    math.sqrt(9 + 16)
                """),
                ["5.0", "25", "7.0"],
                "9 + 16 is 25, and its square root is 5, because 5 × 5 is 25. Square roots come with a decimal point.",
            ),
        ],
        code={"int()", "round()", "abs()", "float()", "math.floor", "math.ceil", "math.sqrt"},
        hint=r"\b(int|round|abs)\(|\bmath\.\w+",
    ),
    Lesson(
        id="random",
        label="random",
        title="random: pick by chance",
        group=NUMBERS,
        before=["lambda", "rounding"],
        explain=[
            "`random.random()` gives a different number every time, from 0 up to, but never quite, 1: such as 0.2531 or 0.9802.",
            "Multiply it by n and drop the decimals to get a whole number from 0 to n - 1: `int(random() * 6)` is 0, 1, 2, 3, 4 or 5.",
            "In these games, functions get `random` as a parameter, so that the checks can hand them a pretend one that always gives the same number, such as `lambda: 0.5`.",
        ],
        example=_code("""
            random = lambda: 0.5
            int(random() * 10)
        """),
        questions=[
            CodeQuestion(
                _code("""
                    random = lambda: 0.25
                    int(random() * 8)
                """),
                ["2", "0.25", "8"],
                "0.25 × 8 is 2.0, and `int` makes it 2.",
            ),
            CodeQuestion(
                _code("""
                    random = lambda: 0.99
                    int(random() * 6)
                """),
                ["5", "6", "0.99"],
                "0.99 × 6 is 5.94, and `int` drops the .94. The answer can never be 6.",
            ),
            CodeQuestion(
                _code("""
                    random = lambda: 0
                    int(random() * 6)
                """),
                ["0", "1", "6"],
                "0 × 6 is 0: the smallest answer you can get.",
            ),
            CodeQuestion(
                _code("""
                    items = ['rock', 'paper', 'scissors']
                    random = lambda: 0.7
                    items[int(random() * len(items))]
                """),
                ["'scissors'", "'paper'", "an error"],
                "0.7 × 3 is 2.1, and `int` makes it 2: the third item.",
            ),
        ],
        code={"random()"},
        params=r"\brandom\b",
        hint=r"\brandom\(\)",
    ),
    Lesson(
        id="strings",
        label="Text",
        title="Text: join, change and fill in",
        group=NUMBERS,
        explain=[
            "Text, a string, goes in quotes: `'hello'`. `+` joins two strings, `len(text)` counts the characters, and `text[0]` is the first one.",
            "`str(7)` turns a number into text, and `text.upper()` gives a copy in capital letters. `'-'.join(words)` makes one string out of a list, with `-` in between.",
            "An f-string has an `f` before the quotes, and puts the values in curly brackets into the text: `f'{name} has {score} points'`.",
        ],
        example=_code("""
            name = 'Sam'
            score = 7
            f'{name} has {score} points'
        """),
        questions=[
            CodeQuestion(
                _code("""
                    word = 'cat'
                    word.upper()
                """),
                ["'CAT'", "'Cat'", "'cat'"],
                "Every letter becomes a capital.",
            ),
            CodeQuestion(
                _code("""
                    age = 7
                    'I am ' + str(age)
                """),
                ["'I am 7'", "'I am age'", "an error"],
                "`str(age)` turns 7 into the text `'7'`, and `+` joins it on. Without `str`, `'I am ' + 7` is an error.",
            ),
            CodeQuestion(
                _code("""
                    name = 'Kai'
                    f'Hi, {name}!'
                """),
                ["'Hi, Kai!'", "'Hi, {name}!'", "'Hi, name!'"],
                "In an f-string, `{name}` is replaced by the value of `name`.",
            ),
            CodeQuestion(
                _code("""
                    seconds = 5
                    f'0:{seconds:02}'
                """),
                ["'0:05'", "'0:5'", "'0:02'"],
                "`:02` writes the number with at least two digits, with a 0 in front if needed. Handy for clocks.",
            ),
            CodeQuestion(
                "'-'.join(['a', 'b', 'c'])",
                ["'a-b-c'", "['a-b-c']", "'abc'"],
                "`join` puts `-` between the items, and gives one string.",
            ),
        ],
        code={"JoinedStr", "str()", ".upper()", ".lower()", ".join()", ".split()", ".strip()"},
        hint=r"f-string|\.(upper|lower|join|split)\(|\bstr\(|= ''",
    ),
]
