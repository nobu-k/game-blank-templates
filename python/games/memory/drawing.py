"""Cards as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.memory.model import Card, Cards


def cards_from(text: str) -> Cards:
    """Builds cards from a list such as '0 up, 1 down, 0 found': a picture and
    a status for each card, in order."""
    cards = []
    for each in text.split(","):
        picture, status = each.split()
        cards.append(Card(int(picture), status))
    return cards


def describe_cards(cards) -> str:
    """Draws cards as a table with a column for each card, the way the checks show them."""
    if len(cards) == 0:
        return "no cards"
    rows = [
        ("index", [str(index) for index in range(len(cards))]),
        ("picture", [str(getattr(card, "picture", None)) for card in cards]),
        ("status", [str(getattr(card, "status", None)) for card in cards]),
    ]
    # At least as wide as 'found', so tables of the same cards line up.
    width = max(5, *(len(cell) for _, cells in rows for cell in cells))
    lines = []
    for label, cells in rows:
        lines.append((label.ljust(8) + "".join(cell.ljust(width + 1) for cell in cells)).rstrip())
    return "\n".join(lines)
