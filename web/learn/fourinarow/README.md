# Build Four in a Row yourself

You write 9 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Four in a Row, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/fourinarow/game.ts`](../../src/games/fourinarow/game.ts), under the
same name.

## The steps

| Step | Function         | What the game does once it works                    | What you practice                     |
| ---: | ---------------- | --------------------------------------------------- | ------------------------------------- |
|    1 | `lowestEmptyRow` | A faint disc shows where yours would land           | Lists in lists, counting down         |
|    2 | `dropDisc`       | Clicked columns get a disc, stacked from the bottom | Copying a list of lists               |
|    3 | `nextDisc`       | Red and yellow take turns                           | `flat`, `filter`, counting            |
|    4 | `validColumns`   | The computer plays, in a random column              | Loops, building a list                |
|    5 | `lineOfFour`     | Four in a row lights up                             | Directions, staying on the board      |
|    6 | `winner`         | The game ends with a winner and keeps a tally       | Loops in loops, objects               |
|    7 | `isFull`         | Draws end the game too                              | Reusing your own functions            |
|    8 | `winningColumn`  | Medium takes its wins and blocks yours              | Trying moves without making them      |
|    9 | `minimax`        | Hard looks five discs ahead                         | Recursion with a limit (the hard one) |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the computer's levels and the mouse, touch and
  keyboard handling are already done and shared with the finished game in
  `src/games/fourinarow/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/fourinarow/game.ts`, so it passes however far a
  learner is.
- The checks for `minimax` use boards with only a few empty spaces, so a
  version that forgets to stop still finishes quickly and shows what's wrong.
- To start over, restore the `step*.ts` files from version control.
