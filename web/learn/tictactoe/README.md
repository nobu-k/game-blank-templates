# Build Tic-Tac-Toe yourself

You write 8 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Tic-Tac-Toe, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/tictactoe/game.ts`](../../src/games/tictactoe/game.ts), under the
same name.

## The steps

| Step | Function       | What the game does once it works                    | What you practice                |
| ---: | -------------- | --------------------------------------------------- | -------------------------------- |
|    1 | `placeMark`    | Clicked squares get an X                            | Copying a list, `null`           |
|    2 | `nextMark`     | X and O take turns                                  | `filter`, counting               |
|    3 | `emptySquares` | The computer plays, on a random free square         | Loops, building a list           |
|    4 | `threeInARow`  | Three in a row lights up                            | Comparing, `&&`                  |
|    5 | `winner`       | The game ends with a winner and keeps a tally       | Searching a list of lists        |
|    6 | `isFull`       | Draws end the game too                              | Reusing your own functions       |
|    7 | `winningMove`  | Medium takes its wins and blocks yours              | Trying moves without making them |
|    8 | `minimax`      | Hard never loses                                    | Recursion (the hard one)         |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the computer's levels and the mouse, touch and
  keyboard handling are already done and shared with the finished game in
  `src/games/tictactoe/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/tictactoe/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
