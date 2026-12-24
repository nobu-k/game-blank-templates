# Build Flood yourself

You write 9 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Flood, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/flood/game.ts`](../../src/games/flood/game.ts), under the same name.

## The steps

| Step | Function          | What the game does once it works                    | What you practice                   |
| ---: | ----------------- | --------------------------------------------------- | ----------------------------------- |
|    1 | `colorAt`         | The all-red board shows its colors                  | Lists in lists                      |
|    2 | `neighborsOf`     | The region's outline takes in the corner's neighbors | Coordinates, `filter`               |
|    3 | `recolor`         | Picking a color paints the region                   | Copying before changing             |
|    4 | `region`          | The region floods across the board                  | Recursion (the hard one)            |
|    5 | `isOneColor`      | You can win, and Best keeps your fewest moves       | `every`, `true` and `false`         |
|    6 | `movesLeft`       | The moves count down, and you can run out           | Arithmetic                          |
|    7 | `regionSizeAfter` | Pointing at a color tells you what it would do      | Combining your own functions        |
|    8 | `bestColor`       | The Hint button suggests a color                    | Finding the largest, ties           |
|    9 | `randomBoard`     | Every new game is a different board                 | Random numbers, building a grid     |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- Until step 9, every game is the same board of diagonal stripes. It is easy
  to fill, so the win and the end of the moves can be tried early on.
- The page, the drawing and the mouse, touch and keyboard handling are already
  done and shared with the finished game in `src/games/flood/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/flood/game.ts`, so it passes however far a
  learner is.
- Good to talk about afterwards: the hint is greedy. It picks the color that
  does the most right now, and that doesn't always fill the board in the
  fewest moves. Can the class find a board where it goes wrong?
- To start over, restore the `step*.ts` files from version control.
