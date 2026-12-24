# Build Bricks yourself

You write 11 small functions, one at a time. After each one, the game can do
something new. Like Snake, Bricks moves by itself: many times a second, the
page moves the ball on a little, and your functions decide where it goes, what
it bounces off and what it breaks.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Bricks, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/bricks/game.ts`](../../src/games/bricks/game.ts), under the same name.

## The steps

| Step | Function          | What the game does once it works                   | What you practice                 |
| ---: | ----------------- | -------------------------------------------------- | --------------------------------- |
|    1 | `paddleX`         | The paddle stops at the walls                      | `Math.min` and `Math.max`         |
|    2 | `moveBall`        | The ball flies off, and away for good              | Objects, `...`, speed × time      |
|    3 | `bounceOffWalls`  | It bounces off the walls and the top               | `if`, `Math.abs`                  |
|    4 | `ballLost`        | A missed ball costs a life, and three end the game | Comparing numbers                 |
|    5 | `overlaps`        | The paddle bounces the ball back up                | Conditions with `&&`              |
|    6 | `bounceOffPaddle` | Where the ball lands on the paddle aims it         | Angles, `Math.sin` (the hard one) |
|    7 | `hitBrick`        | Bricks break, but the ball ploughs on through      | Searching a list for an index     |
|    8 | `bounceOffBrick`  | The ball bounces off the bricks it breaks          | Finding the least of four         |
|    9 | `brickPoints`     | Each brick scores, the higher the more             | Turning a table into a formula    |
|   10 | `buildWall`       | The whole wall of five rows stands there           | Loops in loops                    |
|   11 | `speedFor`        | Each new level has a faster ball                   | Turning a formula into code       |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the timing and the mouse, touch and keyboard handling
  are already done and shared with the finished game in `src/games/bricks/`.
  The game keeps everything in one state value and moves it on with a pure
  function of the state and the seconds that passed (`advance` in
  `gameState.ts`). It moves the ball in many small steps per frame, so a fast
  ball can't jump over a brick: worth a look once the steps are done.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/bricks/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
