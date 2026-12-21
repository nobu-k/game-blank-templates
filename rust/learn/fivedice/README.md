# Five Dice, step by step

`cargo run -p fivedice-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `roll_dice` | The dice roll, and the ones you keep stay put | `enumerate`, `Vec`, `as` |
| 2 | `count_faces` | The tray spots three, four and five of a kind | Counting into an array, `as usize` |
| 3 | `sum_of_dice` | Chance scores what the dice add up to | Adding up in a loop |
| 4 | `upper_score` | Ones to Sixes score | Using your own function |
| 5 | `has_of_a_kind` | Four of a kind counts as three of a kind too | Searching, stopping early |
| 6 | `is_full_house` | The tray spots a full house | `contains` and `&&` |
| 7 | `longest_run` | The tray spots straights | Two counters in one loop (the hard one) |
| 8 | `score_for` | The whole sheet scores | `match` arms with conditions, combining your steps |
| 9 | `upper_bonus` | The 35-point bonus has to be earned | Maps, missing keys and `Option` |
| 10 | `total_score` | The score adds up, and Best remembers your highest | Adding up a map |

The steps start out too simple rather than empty, so the game runs at every
point. Until step 1 the dice tumble but always land on five 1s. The tray under
the dice names what the dice make: that's how steps 2, 5, 6 and 7 show in the
game before `score_for` in step 8 uses them. Until step 5, `has_of_a_kind`
only finds exactly n of a kind. Until step 9 everybody gets the bonus, and
until step 10 the score stays 0, so no best score is saved before the rules
are complete.
