"""
Step 12: shuffle the shapes

Which shape comes next? Picking any shape at random can bring the same one
three times in a row, or keep the long I away for ages. So the game uses a
bag: all seven shapes go in, they come out one at a time in random order,
and once the bag is empty, all seven go back in. That way every shape comes
once in every seven pieces.

`bag` lists the shapes still in the bag. Return the shape to play next and
the bag without it, as a Draw such as Draw(shape='T', bag=['S', 'Z']).

Right now this always takes the first shape, so the pieces come in the same
order every time: I, O, T, S, Z, J, L, and again. Take a random one
instead. int(random() * len(shapes)) is a random position in the list.
Make the new bag without the shape at that position, and leave `bag`
itself as it is: bag.pop() would take the shape out of the game's own bag.
"""

import random

from games.blocks.model import SHAPES, Draw, Shape


def next_from_bag(bag: list[Shape], random=random.random) -> Draw:
    # An empty bag gets all seven shapes again.
    shapes = bag if len(bag) > 0 else SHAPES
    # TODO: take a random shape instead of the first.
    return Draw(shapes[0], shapes[1:])
