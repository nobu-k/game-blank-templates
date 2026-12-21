"""Words for players, pits and stones, for the text under the board."""

from __future__ import annotations


def player_name(player: str) -> str:
    return "Green" if player == "green" else "Purple"


def stone_count(count: int) -> str:
    """Such as "1 stone" or "4 stones"."""
    return f"{count} {'stone' if count == 1 else 'stones'}"


def pit_number(pit: int) -> int:
    """Pits are numbered 1 to 6 on each side, in the order the stones go round,
    so pit 6 is the one next to its player's store."""
    return pit + 1 if pit < 7 else pit - 6
