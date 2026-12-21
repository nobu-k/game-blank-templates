# Checkers, step by step

`cargo run -p checkers-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `is_dark_square` | The board turns into a checkerboard | Remainders with `%`, edges of the board |
| 2 | `start_board` | Twelve pieces each appear | Filling arrays in arrays with loops |
| 3 | `piece_at` | You can pick up your pieces | Checking bounds, `as usize` |
| 4 | `forward_directions` | Arrows show which way a picked piece may go | Structs, `vec!` |
| 5 | `simple_moves` | Pieces move, and the computer answers | Loops that build a `Vec`, `let … else` |
| 6 | `jumps_from` | Pieces jump over the other player's pieces | `if let`, combining conditions with `&&` |
| 7 | `apply_move` | Jumped pieces come off, and kings are crowned | Changing your own copy, `Option` |
| 8 | `legal_moves` | When you can jump, you must | Keeping two `Vec`s apart |
| 9 | `winner` | The game ends when a player can't move | Using your own functions |
| 10 | `count_pieces` | The piece counts at the top work | Counting, `match` |
| 11 | `choose_move` | Medium looks one move ahead (the hard one) | Searching for the best, with ties |
