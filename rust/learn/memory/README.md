# Memory, step by step

`cargo run -p memory-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `can_flip` | Cards turn over when you click them, two at a time | Conditions, counting, `&&` |
| 2 | `make_pairs` | Every picture is there twice, side by side | Loops, `Vec`, `push` |
| 3 | `is_match` | A pair rises and the line under the board says so | Structs, `==` |
| 4 | `end_turn` | Pairs stay face up | `filter`, `if` as a value, `&mut` |
| 5 | `shuffle` | The pairs are mixed up: now it's Memory | Swapping, counting down, `as` (the hard one) |
| 6 | `pairs_found` | The Pairs counter works | Counting |
| 7 | `turns_taken` | The Turns counter works | Dividing whole numbers |
| 8 | `is_won` | The game ends when every pair is found | `all` |
| 9 | `best_after` | The game remembers your best score for each size | `Option`, `match`, `min` |
| 10 | `move_cursor` | You can play with the keyboard | Rows and columns, `%`, `as` |
