# Build Sea Battle yourself

You write 11 small functions, one at a time. After each one, the game can do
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
[`src/games/seabattle/game.ts`](../../src/games/seabattle/game.ts), under the same name.

## The steps

| Step | Function       | What the game does once it works            | What you practice                  |
| ---: | -------------- | ------------------------------------------- | ---------------------------------- |
|    1 | `shipCells`    | Ships are as long as they should be         | Loops, building a list             |
|    2 | `fitsOnGrid`   | Ships can't stick out over the edge         | `every`, limits                    |
|    3 | `touchesFleet` | Ships can't overlap or touch                | Loops inside loops, `Math.abs`     |
|    4 | `randomFleet`  | Random fleets, for you and the computer     | Picking from a list (the hard one) |
|    5 | `hasCell`      | No shooting twice at a square               | Comparing objects, `some`          |
|    6 | `shipAt`       | Shots can hit                               | `find`, your own functions         |
|    7 | `isSunk`       | Ships sink                                  | `every`                            |
|    8 | `shipsLeft`    | The ship counters count down                | `filter` and `length`              |
|    9 | `fleetSunk`    | You can win, and lose                       | Combining your own functions       |
|   10 | `computerShot` | The computer fires at random                | Random choice from a list          |
|   11 | `cellsAround`  | On Hard, the computer hunts around its hits | Coordinates, edges of the grid     |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the mouse, touch and keyboard handling, and the way the
  Hard computer combines your functions are already done, and shared with the
  finished game in `src/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/game.ts`, so it passes however far a learner is.
- To start over, restore the `step*.ts` files from version control.
