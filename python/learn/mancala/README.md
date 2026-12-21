# Mancala, step by step

`python learn.py mancala`, then open the files in this folder in order.

The board is a list of 14 numbers: the stones in each pit and store. Stones
go round counter-clockwise, and so do the numbers:

```
        12  11  10   9   8   7      purple's pits
    13                           6
         0   1   2   3   4   5      green's pits
```

Green's store is 6, on the right, and purple's is 13, on the left.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `pits_of` | Your pits light up, and you and the computer can pick one | `for` loops, `append` |
| 2 | `store_of` | Each store has its owner, and each number at the top counts one | `if`, conditional expressions |
| 3 | `next_pit` | Pointing at a pit shows where its stones will go | Going round: wrapping and skipping |
| 4 | `sow` | The stones go round one at a time | Copying a list, returning two things |
| 5 | `is_extra_turn` | Your last stone in your store gives you another turn | Returning a comparison |
| 6 | `opposite_pit` | Pointing at a pit shows the stones a capture would take | Finding a rule in numbers |
| 7 | `capture` | Landing in an empty pit of yours takes the stones across | `in`, combining tests |
| 8 | `is_over` | The game ends when one side runs out of stones | `all`, `or` |
| 9 | `sweep` | The stones left at the end go to their owner's store | Loops inside loops |
| 10 | `winner` | The game says who won | Comparing, `None` |
| 11 | `choose_move` | Medium goes for extra turns and captures | List comprehensions, choosing between lists |
