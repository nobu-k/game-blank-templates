# Build Minesweeper yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Minesweeper, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/minesweeper/game.ts`](../../src/games/minesweeper/game.ts), under
the same name.

## The steps

| Step | Function           | What the game does once it works                    | What you practice               |
| ---: | ------------------ | --------------------------------------------------- | ------------------------------- |
|    1 | `reveal`           | Clicked squares open                                | Lists in lists, copying objects |
|    2 | `neighborsOf`      | Open squares count their neighbors: 8, 5 or 3       | Loops in loops, edges           |
|    3 | `placeMines`       | Mines hide under the squares, never under the first | Random picks without repeats    |
|    4 | `countMinesAround` | The numbers count mines                             | `filter`, your own functions    |
|    5 | `revealArea`       | Empty areas open all at once                        | Recursion (the hard one)        |
|    6 | `toggleFlag`       | Right-click plants a flag, and takes it away        | `!`, the same trick as step 1   |
|    7 | `minesLeft`        | The Mines counter goes down as you flag             | Counting                        |
|    8 | `isWon`            | You can win, and your best time is kept             | `every`, or stopping early      |
|    9 | `revealMines`      | Losing shows where all the mines were               | `map` with a condition          |
|   10 | `chord`            | Clicking a number clears around it                  | Putting it all together         |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps. Until step 4,
  `countMinesAround` counts every neighbor, which is how step 2 shows.
- The page, the drawing, the timer and the mouse, keyboard and touch handling
  are already done and shared with the finished game in `src/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/minesweeper/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
