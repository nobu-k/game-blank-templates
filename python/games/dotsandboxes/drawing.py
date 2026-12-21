"""Games drawn as text, for the learner's checks and the tests. Nothing here
uses the functions in game.py, so a check can never be wrong because a step is."""

from __future__ import annotations

from games.dotsandboxes.model import Box, GameState, Line, Owners, Player


def game_from(drawing: str, turn: Player = "blue") -> GameState:
    """Builds a game from a drawing that looks like the board:

        ·───·───·
        │ B │
        ·───·   ·
            │ R
        ·   ·───·

    · are the dots, ─── and │ the lines that are drawn, and B or R the owner
    of a box: blue or red. The number of dots in the top row sets the size.
    Rows may be indented and may leave out spaces at the end.
    """
    rows = drawing.split("\n")
    while rows and rows[0].strip() == "":
        rows.pop(0)
    while rows and rows[-1].strip() == "":
        rows.pop()
    indent = rows[0].index("·")
    text = [row[indent:] for row in rows]
    size = text[0].count("·") - 1

    lines: list[Line] = []
    owners: Owners = [[None] * size for _ in range(size)]
    for index, chars in enumerate(text):
        row = index // 2
        if index % 2 == 0:
            for col in range(size):
                if "─" in chars[4 * col + 1 : 4 * col + 4]:
                    lines.append(Line("across", col, row))
            continue
        for col in range(size + 1):
            if chars[4 * col : 4 * col + 1] == "│":
                lines.append(Line("down", col, row))
            owner = chars[4 * col + 2 : 4 * col + 3]
            if col < size and owner == "B":
                owners[row][col] = "blue"
            if col < size and owner == "R":
                owners[row][col] = "red"
    return GameState(size, lines, owners, turn)


def owners_from(drawing: str) -> Owners:
    """Builds the owners from a drawing such as "B R . / . . R", top row first."""
    names = {"B": "blue", "R": "red"}
    return [[names.get(owner) for owner in row.split()] for row in drawing.split("/")]


def draw_owners(owners) -> str:
    """Draws owners the way owners_from reads them, one row per line."""
    if not isinstance(owners, list):
        return repr(owners)
    letters = {"blue": "B", "red": "R", None: "."}
    rows = []
    for row in owners:
        if isinstance(row, list):
            rows.append(" ".join(letters.get(owner, "?") if isinstance(owner, (str, type(None))) else "?" for owner in row))
        else:
            rows.append(repr(row))
    return "\n".join(rows)


def has_line(lines, line: Line) -> bool:
    """Whether lines has a line equal to line."""
    return any(isinstance(each, Line) and each == line for each in lines)


def sides_of(box: Box) -> list[Line]:
    """The four sides of a box."""
    col, row = box
    return [Line("across", col, row), Line("across", col, row + 1), Line("down", col, row), Line("down", col + 1, row)]


def boxes_beside(line: Line, size: int) -> list[Box]:
    """The boxes on either side of a line that are on the board."""
    dir, col, row = line
    boxes = [Box(col, row - 1), Box(col, row)] if dir == "across" else [Box(col - 1, row), Box(col, row)]
    return [box for box in boxes if 0 <= box.col < size and 0 <= box.row < size]


def count_sides(lines, box: Box) -> int:
    return len([side for side in sides_of(box) if has_line(lines, side)])


def draw_board(size: int, lines, owners=None, line: Line | None = None, box: Box | None = None) -> str:
    """Draws a board the way game_from reads it. line can point out one line,
    drawn as ═══ or ║, and box one box, which gets a ?."""
    rows = []
    for row in range(size + 1):
        dots = "·"
        for col in range(size):
            each = Line("across", col, row)
            dots += "═══" if each == line else "───" if has_line(lines, each) else "   "
            dots += "·"
        rows.append(dots)
        if row == size:
            break
        boxes = ""
        for col in range(size + 1):
            each = Line("down", col, row)
            boxes += "║" if each == line else "│" if has_line(lines, each) else " "
            if col == size:
                break
            owner = owner_at(owners, row, col)
            name = "B" if owner == "blue" else "R" if owner == "red" else " "
            boxes += f" {'?' if box == Box(col, row) else name} "
        rows.append(boxes)
    return "\n".join(row.rstrip() for row in rows)


def owner_at(owners, row: int, col: int):
    """owners[row][col], or None where owners has no such box."""
    try:
        owner = owners[row][col]
    except (IndexError, KeyError, TypeError):
        return None
    return owner if owner in ("blue", "red") else None


def draw(game: GameState, line: Line | None = None, box: Box | None = None) -> str:
    """Draws a game the way game_from reads it, with one line or box marked."""
    return draw_board(game.size, game.lines, game.owners, line, box)


def draw_lines(lines, size: int) -> str:
    """Lines drawn on an empty board, and how many there are."""
    if not isinstance(lines, (list, tuple)):
        return repr(lines)
    for each in lines:
        if not isinstance(each, Line):
            return f"a list with {each!r} in it, which is not a Line"
    count = f"({len(lines)} {'line' if len(lines) == 1 else 'lines'})"
    return f"{draw_board(size, lines)}\n{count}"


def describe_game(game) -> str:
    """A game as a drawing and whose turn it is, for the checks."""
    if not isinstance(game, GameState):
        return repr(game)
    if not isinstance(game.lines, (list, tuple)):
        return f"a GameState with lines={game.lines!r}"
    return f"{draw(game)}\nturn: {game.turn!r}"
