# Twenty-One, step by step

`python learn.py twentyone`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `new_deck` | The deck has all 52 cards instead of four aces | A loop inside a loop, dataclasses |
| 2 | `card_label` | Aces, jacks, queens and kings show A, J, Q and K | `if` and `return`, strings |
| 3 | `shuffle` | Every round deals different cards | Swapping, counting down (the hard one) |
| 4 | `card_value` | J, Q and K count 10 in the totals | `min` |
| 5 | `hand_value` | An ace counts 11 when that's better | Adding up, a rule with an exception |
| 6 | `is_bust` | Going over 21 ends the round | Returning a comparison |
| 7 | `is_natural` | Twenty-one in two cards ends the round at once | `and` |
| 8 | `dealer_should_hit` | The dealer draws until reaching 17 | Following a fixed rule |
| 9 | `outcome` | The table says who won | Checks in the right order |
| 10 | `payout` | You win and lose chips, and the game can end | Choosing by a string, rounding down with `//` |

Until step 3 the deck isn't shuffled, so every round deals the same cards in
the same order. Until step 9 every round ends in a push, and until step 10
the chips never change, so nobody can lose before the rules are complete.
