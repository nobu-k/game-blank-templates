"""The hand-made puzzles. Each has one solution that line logic alone finds."""

from __future__ import annotations

from games.nonogram.grids import grid_from
from games.nonogram.model import Picture, PictureColor


def picture(name: str, color: PictureColor, drawing: str) -> Picture:
    return Picture(name, color, grid_from(drawing))


PICTURES: dict[int, list[Picture]] = {
    5: [
        picture(
            "a heart",
            "red",
            """
            . # . # .
            # # # # #
            # # # # #
            . # # # .
            . . # . .
            """,
        ),
        picture(
            "a house",
            "yellow",
            """
            . . # . .
            . # # # .
            # # # # #
            . # . # .
            . # . # .
            """,
        ),
        picture(
            "a tree",
            "green",
            """
            . . # . .
            . # # # .
            # # # # #
            . . # . .
            . . # . .
            """,
        ),
        picture(
            "a bell",
            "yellow",
            """
            . . # . .
            . # # # .
            . # # # .
            # # # # #
            . . # . .
            """,
        ),
        picture(
            "a sailboat",
            "blue",
            """
            . . # . .
            . . # # .
            . . # . .
            # # # # #
            . # # # .
            """,
        ),
        picture(
            "a cat",
            "purple",
            """
            # . . . #
            # # . # #
            # # # # #
            # . # . #
            . # # # .
            """,
        ),
    ],
    10: [
        picture(
            "a cat",
            "purple",
            """
            . # . . . . . . # .
            . # # . . . . # # .
            . # # # # # # # # .
            # # # # # # # # # #
            # # . # # # # . # #
            # # # # # # # # # #
            # # # . # # . # # #
            . # # # . . # # # .
            . . # # # # # # . .
            . . . # # # # . . .
            """,
        ),
        picture(
            "a sailboat",
            "blue",
            """
            . . . . # . . . . .
            . . . . # # . . . .
            . . . . # # # . . .
            . . . . # # # # . .
            . . . . # # # # # .
            . . . . # . . . . .
            # # # # # # # # # #
            . # # # # # # # # .
            . . # # # # # # . .
            # . # # . # # . # #
            """,
        ),
        picture(
            "a mushroom",
            "red",
            """
            . . . # # # # . . .
            . # # # # # # # # .
            # # . . # # . . # #
            # # # # # # # # # #
            # . # # . . # # . #
            . # # # # # # # # .
            . . . # . . # . . .
            . . . # . . # . . .
            . . . # . . # . . .
            . . . # # # # . . .
            """,
        ),
        picture(
            "a pine tree",
            "green",
            """
            . . . . # # . . . .
            . . . # # # # . . .
            . . # # # # # # . .
            . . . . # # . . . .
            . . # # # # # # . .
            . # # # # # # # # .
            . . . # # # # . . .
            . # # # # # # # # .
            # # # # # # # # # #
            . . . . # # . . . .
            """,
        ),
        picture(
            "an umbrella",
            "purple",
            """
            . . . . # # . . . .
            . . # # # # # # . .
            . # # # # # # # # .
            # # # # # # # # # #
            # . # . # # . # . #
            . . . . # # . . . .
            . . . . # # . . . .
            . . . . # # . . . .
            . # # . # # . . . .
            . . # # # . . . . .
            """,
        ),
        picture(
            "a fish",
            "yellow",
            """
            . . . . . . . . . .
            . . . . # # # # . .
            # . . # # # # # # .
            # # . # # # . # # #
            . # # # # # # # # #
            . # # # # # # # # #
            # # . # # # # # # #
            # . . # # # # # # .
            . . . . # # # # . .
            . . . . . . . . . .
            """,
        ),
    ],
}
