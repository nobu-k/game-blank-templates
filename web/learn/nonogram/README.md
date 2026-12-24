# Build Nonogram yourself

You write 9 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Nonogram, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/nonogram/game.ts`](../../src/games/nonogram/game.ts), under the same name.

## The steps

| Step | Function        | What the game does once it works                    | What you practice                 |
| ---: | --------------- | --------------------------------------------------- | --------------------------------- |
|    1 | `cellAt`        | Clicked squares fill in, and touching ones join up  | Lists in lists, `undefined`       |
|    2 | `nextMark`      | Clicks go round: filled, crossed out, empty         | `if` and `return`                 |
|    3 | `rowOf`         | Numbers appear beside the rows                      | Reading a list from a list        |
|    4 | `columnOf`      | ... and above the columns                           | `map`                             |
|    5 | `runsOf`        | The numbers become real clues: 2 1, not 3           | Loops, counting (the hard one)    |
|    6 | `lineDone`      | Numbers turn grey once their line matches           | Comparing lists                   |
|    7 | `isSolved`      | The picture appears, and the best time is kept      | `every`, putting functions together |
|    8 | `paintLine`     | Dragging marks a whole line                         | `Math.abs`, `min` and `max`, loops |
|    9 | `randomPicture` | Random puzzles, as many as you like                 | Random numbers, lists of lists    |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse, touch and keyboard handling are already
  done and shared with the finished game in `src/games/nonogram/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/nonogram/game.ts`, so it passes however far a
  learner is.
- The clues come from the learner's `rowOf`, `columnOf` and `runsOf`: that's
  `cluesFor` in `gameState.ts`. So does the check for a solved puzzle, which
  compares the grid with the clues, never with the stored picture.
- Nobody has to write a solver. `solver.ts` works out a puzzle line by line,
  the way people do. A test uses it to make sure every hand-made picture has
  one answer that needs no guessing, and the game uses it to skip random
  pictures that would need guessing.
- To start over, restore the `step*.ts` files from version control.
