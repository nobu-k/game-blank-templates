# Build Falling Blocks yourself

You write 12 small functions, one at a time. After each one, the game can do
something new. Like Snake, this game moves by itself: the page lets the piece
fall a row at a time, and your functions decide where it can go, what happens
when it lands and how many points that's worth.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Falling Blocks, and put your editor next to
the browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/blocks/game.ts`](../../src/games/blocks/game.ts), under the same name.

## The steps

| Step | Function       | What the game does once it works                      | What you practice                  |
| ---: | -------------- | ----------------------------------------------------- | ---------------------------------- |
|    1 | `movePiece`    | A square falls, and the arrow keys move it            | Copying an object with `...`       |
|    2 | `cellsOf`      | The pieces get their shapes                           | `map`, from box to well            |
|    3 | `fits`         | The walls stop the pieces                             | `every`, conditions in order       |
|    4 | `lockPiece`    | Pieces pile up, and the game ends at the top          | Copying lists in lists             |
|    5 | `dropDistance` | An outline shows where the piece lands; Space drops   | `while` loops with a limit         |
|    6 | `rotate`       | Up and X turn the piece                               | Turning coordinates                |
|    7 | `wallKick`     | Pieces turn next to a wall too                        | Trying options, returning early    |
|    8 | `fullRows`     | Full rows flash and count as Lines                    | Searching rows                     |
|    9 | `clearRows`    | Full rows disappear and the rest moves down           | `filter`, new rows (the hard one)  |
|   10 | `scoreFor`     | You score points, more for several rows at once       | Turning a formula into code        |
|   11 | `speedFor`     | Every ten rows, the pieces fall faster                | `Math.min`                         |
|   12 | `nextFromBag`  | The shapes come in random order, each once in seven   | Random picks without repeats       |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the timing and the keyboard and touch handling are
  already done and shared with the finished game in `src/games/blocks/`. The
  game keeps everything in one state value and moves it on with a pure
  function of the state and the seconds that passed (`advance` in
  `gameState.ts`), which is worth a look once the steps are done.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/blocks/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
