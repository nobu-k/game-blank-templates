# Sea Battle, step by step

`cargo run -p seabattle-learn`, then open the files in `src/` in order.

| Step | Function | What the game does once it works | What you practice |
| ---: | --- | --- | --- |
| 1 | `ship_cells` | Ships are as long as they should be | Loops, building a Vec, `match` |
| 2 | `fits_on_grid` | Ships can't stick out over the edge | `all`, limits |
| 3 | `touches_fleet` | Ships can't overlap or touch | Loops inside loops, `abs` |
| 4 | `random_fleet` | Random fleets, for you and the computer | Picking from a Vec (the hard one) |
| 5 | `has_cell` | No shooting twice at a square | Comparing values, `contains` |
| 6 | `ship_at` | Shots can hit | `Option`, your own functions |
| 7 | `is_sunk` | Ships sink | `all` |
| 8 | `ships_left` | The ship counters count down | `filter` and `count` |
| 9 | `fleet_sunk` | You can win, and lose | Combining your own functions |
| 10 | `computer_shot` | The computer fires at random | Random choice from a Vec |
| 11 | `cells_around` | On Hard, the computer hunts around its hits | Coordinates, edges of the grid |
