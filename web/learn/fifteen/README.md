# Build the 15 Puzzle yourself

You write 9 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick the 15 Puzzle, and put your editor next to
the browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/fifteen/game.ts`](../../src/games/fifteen/game.ts), under the same name.

## The steps

| Step | Function       | What the game does once it works                    | What you practice               |
| ---: | -------------- | --------------------------------------------------- | ------------------------------- |
|    1 | `cellOf`       | The tiles sit in rows instead of one long line      | Dividing and `%`                |
|    2 | `findGap`      | Tile 1 comes back, and the gap is in its corner     | Searching a list                |
|    3 | `slide`        | A click makes a tile jump into the gap              | Copying a list, swapping        |
|    4 | `canSlide`     | Only tiles next to the gap can move                 | Rows and columns, `Math.abs`    |
|    5 | `formatTime`   | The timer shows minutes and seconds                 | Dividing again, `padStart`      |
|    6 | `isSolved`     | The game notices when you've solved it              | Loops that stop early           |
|    7 | `shuffle`      | New game shuffles the tiles: a real puzzle          | Random choices, repeating       |
|    8 | `tileForArrow` | You can play with the arrow keys                    | Directions, staying on the board|
|    9 | `slideLine`    | A click slides a whole row or column at once        | Putting your functions together |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse and keyboard handling are already done and
  shared with the finished game in `src/games/fifteen/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/fifteen/game.ts`, so it passes however far a
  learner is.
- Step 7 explains why the puzzle is shuffled with random slides: half of all
  orders of the tiles can't be solved. `isSolvable` in
  `src/games/fifteen/testPuzzles.ts` shows the rule, if your class wants to go further.
- To start over, restore the `step*.ts` files from version control.
