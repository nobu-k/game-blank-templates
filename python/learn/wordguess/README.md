# Word Guess, step by step

`python learn.py wordguess`, then open the files in this folder in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `masked_word` | Letters you guess show up in the word | Loops over a string, `in` |
| 2 | `letter_for_key` | You can type letters on your keyboard | Strings, `None`, `and` |
| 3 | `is_miss` | Wrong letters are listed, and the game says no to them | `not in` |
| 4 | `misses_left` | A balloon pops for every wrong letter, and you can lose | Counting with your own function |
| 5 | `add_guess` | A letter you tried before costs nothing | New lists instead of `append` |
| 6 | `letter_state` | Keys turn green or get crossed out | More than one `return` |
| 7 | `is_won` | You can win | Using an earlier step |
| 8 | `pick_word` | Every game has a new word and clue | Random positions in a list |
| 9 | `streak_after` | Streak and Best count your wins in a row | Objects with named fields, `max` |

Until step 8, every game has the same word, BANANA, the first one on the
list. That makes the early steps quick to try out: guess A first to see it
in three places. The words and their clues are in
`games/wordguess/words.py`.
