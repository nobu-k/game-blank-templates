"""
Step 1: keys for the pads

The four pads are numbered from 0 to 3, starting at the top left. Each one
has a number key and an arrow key:

    pad 0          pad 1
    key 1 or ↑     key 2 or →

    pad 2          pad 3
    key 3 or ←     key 4 or ↓

When a key goes down, the game asks this function which pad it presses.
`key` is the name of the key, as pygame.key.name() gives it: '1', '2', '3'
and '4' for the number keys, and 'up', 'right', 'left' and 'down' for the
arrows.

Return the number of the pad that `key` presses, or None for any other key:
None means "no pad".

Right now no key presses a pad, so you can only click them. Try that first:
each pad lights up and plays its own note.
"""

from games.echo.model import Pad


def pad_for_key(key: str) -> Pad | None:
    # TODO: replace this line.
    return None
