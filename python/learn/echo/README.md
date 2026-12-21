# Echo, step by step

`python learn.py echo`, then open the files in this folder in order.

Echo is a memory game, and one of the easiest here: each function is only a
few lines long. Four pads light up one after the other, each with its own
note. You press them back in the same order, and each round adds a pad.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `pad_for_key` | Keys 1 to 4 and the arrow keys press the pads | `if`, `or`, `None` |
| 2 | `is_round_complete` | A round ends, and the next one has one more pad | `len`, comparing with `==` |
| 3 | `extend_sequence` | Each round adds a random pad | Random numbers, `int` |
| 4 | `is_correct_so_far` | A wrong pad ends the game | `for` loops over two lists |
| 5 | `lit_pad_at` | The game plays the whole sequence | Time as a place in a list (the hard one) |
| 6 | `speed_for` | Each round plays a little faster | Turning a formula into code |
| 7 | `best_after` | Best keeps your highest score | `max` |

Until step 5, the game only lights up the newest pad of the sequence: a
harder game, but a real one.

The notes are made in `games/echo/sound.py` as raw 16-bit samples with
pygame's mixer: no sound files. M switches the sound on and off. Without a
sound device the game plays silently.
