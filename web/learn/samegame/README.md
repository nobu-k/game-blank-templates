# Build SameGame yourself

You write 13 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, and put your editor next to the browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/samegame/game.ts`](../../src/games/samegame/game.ts), under the same name.

## The steps

| Step | Function            | What the game does once it works                 | What you practice              |
| ---: | ------------------- | ------------------------------------------------ | ------------------------------ |
|    1 | `randomColor`       | The all-red board gets its colors                | Random whole numbers           |
|    2 | `tileAt`            | The tile under the mouse lights up               | Lists in lists, `undefined`    |
|    3 | `removeFromColumn`  | Clicked tiles disappear and the ones above fall  | `filter`                       |
|    4 | `neighborsOf`       | A plus lights up, and a click blasts it away     | Coordinates, objects           |
|    5 | `matchingNeighbors` | Only neighbors of the same color light up        | Combining your own functions   |
|    6 | `groupAt`           | Whole groups light up and disappear              | Recursion, sets (the hard one) |
|    7 | `isRemovable`       | Single tiles are safe                            | Conditions                     |
|    8 | `closeGaps`         | Columns slide over to fill a gap                 | `filter` on a list of lists    |
|    9 | `countTiles`        | The Tiles counter works                          | Adding up                      |
|   10 | `groupScore`        | You score points                                 | Turning a formula into code    |
|   11 | `hasMoves`          | The game ends and remembers your best score      | Searching, stopping early      |
|   12 | `clampCell`         | You can play with the keyboard                   | Limits, edge cases             |
|   13 | `undo`              | Undo brings the tiles back                       | State without changing it      |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse and keyboard handling are already done and
  shared with the finished game in `src/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/game.ts`, so it passes however far a learner is.
- To start over, restore the `step*.ts` files from version control.
