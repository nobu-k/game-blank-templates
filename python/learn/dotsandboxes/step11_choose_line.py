"""
Step 11: take what's on offer

This picks the line the computer draws on Medium. The code below picks a
random safe line, or any free line when no line is safe. But when you leave
a box with three sides, the computer doesn't take it. Make it take boxes
first:

  1. Find the free lines that complete a box: the ones for which your
     completed_by doesn't return an empty list.
  2. If there are any, pick one of them. If there are none, pick from the
     safe lines as below, and if there are none of those either, from all
     free lines.

random() gives a number from 0 up to, but not including, 1. So
int(random() * len(choices)) is a random position in `choices`. Once every
line is drawn, the lists are empty, and this returns None.
"""

import random

from games.dotsandboxes.model import GameState, Line
from learn.dotsandboxes.step02_all_lines import all_lines
from learn.dotsandboxes.step03_is_drawn import is_drawn
from learn.dotsandboxes.step06_completed_by import completed_by
from learn.dotsandboxes.step10_safe_lines import safe_lines


def choose_line(state: GameState, random=random.random) -> Line | None:
    # TODO: take a box whenever a line completes one.
    lines, size = state.lines, state.size
    free = [line for line in all_lines(size) if not is_drawn(lines, line)]
    safe = safe_lines(lines, size)
    choices = safe if safe else free
    if not choices:
        return None
    return choices[int(random() * len(choices))]
