# Build Towers yourself

You write 9 small functions, one at a time. After each one, the game can do
something new. The last big one is a solver that calls itself.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Towers, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/towers/game.ts`](../../src/games/towers/game.ts), under the same
name.

## The steps

| Step | Function      | What the game does once it works                        | What you practice                       |
| ---: | ------------- | ------------------------------------------------------- | --------------------------------------- |
|    1 | `startPegs`   | The tower stands on the left peg                        | Lists in lists, counting down           |
|    2 | `topDisc`     | Clicking a peg lifts its top disc                       | The last item of a list                 |
|    3 | `move`        | Discs move from peg to peg, anywhere for now            | New lists with `map`, `slice` and `...` |
|    4 | `canMove`     | A disc only goes on a larger one, and arrows show where | Conditions, using your own functions    |
|    5 | `isSolved`    | You can win, and Best keeps your fewest moves           | `true` and `false`                      |
|    6 | `fewestMoves` | Fewest shows the moves you need                         | Powers of two                           |
|    7 | `spareOf`     | Watch moves the two smallest discs                      | A little arithmetic                     |
|    8 | `solve`       | Watch moves the whole tower                             | Recursion (the hard one)                |
|    9 | `rating`      | The panel at the end rates your game                    | `if` statements in order                |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse, touch and keyboard handling are already
  done and shared with the finished game in `src/games/towers/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/towers/game.ts`, so it passes however far a
  learner is.
- Good to talk about afterwards: why `solve` always finds the fewest moves, and
  why that number, `fewestMoves`, is twice the one for a disc fewer, plus 1.
  Watch with 7 discs shows how the smallest disc moves every other turn.
- To start over, restore the `step*.ts` files from version control.
