# Build Memory yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Memory, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/memory/game.ts`](../../src/games/memory/game.ts), under the same name.

## The steps

| Step | Function     | What the game does once it works                   | What you practice                      |
| ---: | ------------ | -------------------------------------------------- | -------------------------------------- |
|    1 | `canFlip`    | Cards turn over when you click them, two at a time | Conditions, counting                   |
|    2 | `makePairs`  | Every picture is there twice, side by side         | Loops, `push`                          |
|    3 | `isMatch`    | A pair rises and the line under the board says so  | Objects, `===`                         |
|    4 | `endTurn`    | Pairs stay face up                                 | `filter`, `map`, copying objects       |
|    5 | `shuffle`    | The pairs are mixed up: now it's Memory            | Swapping, counting down (the hard one) |
|    6 | `pairsFound` | The Pairs counter works                            | Counting                               |
|    7 | `turnsTaken` | The Turns counter works                            | Dividing, rounding down                |
|    8 | `isWon`      | The game ends when every pair is found             | `every`                                |
|    9 | `bestAfter`  | The game remembers your best score for each size   | `null`, the smaller of two             |
|   10 | `moveCursor` | You can play with the keyboard                     | Rows and columns, `%`                  |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The pairs stay side by side until step 5, so steps 3 and 4 are quick to try
  out.
- The page, the drawing, the pause after a turn and the mouse and keyboard
  handling are already done and shared with the finished game in
  `src/games/memory/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks
  on the solutions in `src/games/memory/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
