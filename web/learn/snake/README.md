# Build Snake yourself

You write 9 small functions, one at a time. After each one, the game can do
something new. Snake is the first game here that moves by itself: the page
moves the snake one cell at a time, and your functions decide where it goes.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Snake, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/snake/game.ts`](../../src/games/snake/game.ts), under the same name.

## The steps

| Step | Function         | What the game does once it works                 | What you practice             |
| ---: | ---------------- | ------------------------------------------------ | ----------------------------- |
|    1 | `nextCell`       | The snake sets off, but leaves a trail           | `if`, making objects          |
|    2 | `moveSnake`      | It slithers along without a trail                | `slice` and `...`             |
|    3 | `turn`           | The arrow keys steer it, but never straight back | Objects as lookup tables      |
|    4 | `hitsWall`       | Running into a wall ends the game                | Conditions with `\|\|`        |
|    5 | `sameCell`       | The snake eats the apple and scores a point      | Comparing objects, `&&`       |
|    6 | `randomFreeCell` | Apples pop up anywhere the snake isn’t           | Loops in loops (the hard one) |
|    7 | `moveOrGrow`     | Each apple makes the snake longer                | Combining your own functions  |
|    8 | `hitsItself`     | Biting your own body ends the game               | `some`, leaving out the head  |
|    9 | `speedFor`       | The longer the snake, the faster it goes         | Turning a formula into code   |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the timing and the keyboard and touch handling are
  already done and shared with the finished game in `src/games/snake/`. The
  game keeps everything in one state value and moves it on with a pure
  function of the state and the seconds that passed (`advance` in
  `gameState.ts`), which is worth a look once the steps are done.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/snake/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
