"""
Step 7: shuffle the tiles

New game takes the solved puzzle and shuffles it with this function. Right
now it returns the tiles as they are, so every game starts out solved.

Why not put the tiles in a random order? Because half of all orders can
never be solved, however hard you try! So make `moves` random slides
instead, the way you would mix up a real puzzle. Every slide can be undone,
so the puzzle can always be solved.

  1. Start with result = tiles.
  2. Repeat `moves` times:
       - Make a list of the indexes of every tile that can slide. Go
         through all the indexes of result: your `can_slide` knows.
       - Pick one of them at random: random() times the length of that
         list, rounded down with int(), is a random place in it.
       - Slide it: result = slide(result, ...).
  3. Return result.

Use random() as you would random.random() from Python's random module. The
checks pass their own `random`, so they know what to expect.
"""

import random

from games.fifteen.model import Tiles
from learn.fifteen.step03_slide import slide
from learn.fifteen.step04_can_slide import can_slide


def shuffle(tiles: Tiles, moves: int, size: int, random=random.random) -> Tiles:
    # TODO: replace this line.
    return tiles
