# Build Sudoku yourself

You write 11 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Sudoku, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/sudoku/game.ts`](../../src/games/sudoku/game.ts), under the same name.

## The steps

| Step | Function          | What the game does once it works                      | What you practice                   |
| ---: | ----------------- | ----------------------------------------------------- | ----------------------------------- |
|    1 | `rowOf`           | A click lights up the cell's row                      | Dividing and rounding down          |
|    2 | `colOf`           | ... and its column                                    | `%`, what's left over               |
|    3 | `boxOf`           | ... and its 3 × 3 box                                 | Using your own functions            |
|    4 | `setValue`        | You can write digits into the grid                    | Copying a list                      |
|    5 | `toggleMark`      | Pencil marks                                          | `includes`, `filter` and `...`      |
|    6 | `peers`           | A new digit rubs out the same pencil marks around it  | Loops, `\|\|`                        |
|    7 | `conflicts`       | Clashing digits turn red                              | `some`, putting functions together  |
|    8 | `candidates`      | Fill marks pencils in the digits that fit             | `map` and `filter`                  |
|    9 | `singleCandidate` | Hint fills in a cell                                  | Stopping early, objects, `null`     |
|   10 | `isSolved`        | The game ends and remembers your best time            | Combining conditions                |
|   11 | `solve`           | Give up shows the solution                            | Recursion, backtracking (the hard one) |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse and keyboard handling are already done and
  shared with the finished game in `src/games/sudoku/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/sudoku/game.ts`, so it passes however far a
  learner is.
- Nobody has to write a puzzle generator: the puzzles are in
  `src/games/sudoku/puzzles.ts`, made by `puzzleMaker.ts` next to it. Each has
  exactly one solution. Easy ones need only cells where one digit fits, so Hint
  can solve them on its own; Medium ones also need digits that fit in only one
  cell of a row, column or box; Hard ones need pencil-mark tricks too. They're
  also picked so that the plain backtracking of step 11 solves them in a blink.
- Before Hint fills a cell, it checks the player's digits against the stored
  solution and points out a wrong one. That part is in `gameState.ts`, not a step.
- To start over, restore the `step*.ts` files from version control.
