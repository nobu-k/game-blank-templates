# Build Dots and Boxes yourself

You write 11 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Dots and Boxes, and put your editor next to
the browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/dotsandboxes/game.ts`](../../src/games/dotsandboxes/game.ts), under
the same name.

## The steps

| Step | Function      | What the game does once it works                          | What you practice                   |
| ---: | ------------- | --------------------------------------------------------- | ----------------------------------- |
|    1 | `nearestLine` | The line you point at lights up, and a click draws it     | `Math.round`, `Math.floor`, objects |
|    2 | `allLines`    | Guides show every line, and the computer answers yours    | Loops inside loops, `<` and `<=`    |
|    3 | `isDrawn`     | Every line can be drawn only once                         | `some`, comparing objects           |
|    4 | `sidesDrawn`  | Boxes with three sides light up                           | Lists of objects, `filter`          |
|    5 | `boxesOf`     | Pointing at a line shows your mark in the boxes beside it | Staying on the board                |
|    6 | `completedBy` | That mark shows only where the line completes a box       | Reusing your own functions          |
|    7 | `drawLine`    | Completed boxes are yours, and you draw again             | Copying lists of lists              |
|    8 | `scores`      | The numbers at the top count the boxes                    | `flat`, counting                    |
|    9 | `isOver`      | The game ends and says who won                            | Comparing lengths                   |
|   10 | `safeLines`   | Medium stops handing you boxes                            | `every`, combining tests            |
|   11 | `chooseLine`  | Medium takes every box you leave open                     | Choosing between lists              |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the computer's levels and the mouse, touch and
  keyboard handling are already done and shared with the finished game in
  `src/games/dotsandboxes/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/dotsandboxes/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
