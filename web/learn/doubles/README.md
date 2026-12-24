# Build Doubles yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Doubles, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/doubles/game.ts`](../../src/games/doubles/game.ts), under the same name.

## The steps

| Step | Function        | What the game does once it works                       | What you practice                 |
| ---: | --------------- | ------------------------------------------------------ | --------------------------------- |
|    1 | `emptyCells`    | Two 2s appear on the empty board                       | A loop in a loop, lists of objects|
|    2 | `addRandomTile` | New tiles land on random squares, sometimes a 4        | Random choices, copying a board   |
|    3 | `slideRow`      | The arrows slide the tiles (all of them to the left)   | `filter`, filling up a list       |
|    4 | `mergeRow`      | Equal tiles merge into one worth double                | Looking at neighbors in a list    |
|    5 | `moveLeft`      | Score and Best count the merges                        | Adding up as you go               |
|    6 | `rotate`        | → works: the board turns, moves left and turns back    | Rows and columns, `reverse`       |
|    7 | `move`          | Every arrow and swipe works: the whole game            | Reusing a function by turning     |
|    8 | `canMove`       | The game ends when nothing can move                    | Reasoning, `||`                   |
|    9 | `highestTile`   | The way to 1024 lights up, and 1024 wins               | Finding the biggest number        |
|   10 | `undo`          | Undo takes back the last move                          | State without changing it         |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The idea to talk about is step 7: one function, `moveLeft`, does all four
  directions, because the board is turned until the arrow points left. The
  starter of `move` already does it for →, as an example to follow.
- The page, the drawing, the swipes and the keys are already done and shared
  with the finished game in `src/games/doubles/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/doubles/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
