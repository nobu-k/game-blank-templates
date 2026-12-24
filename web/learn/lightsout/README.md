# Build Lights Out yourself

You write 8 small functions, one at a time. After each one, the game can do
something new. This is the easiest game here: a good one to start with.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Lights Out, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/lightsout/game.ts`](../../src/games/lightsout/game.ts), under the
same name.

## The steps

| Step | Function       | What the game does once it works                    | What you practice                  |
| ---: | -------------- | --------------------------------------------------- | ---------------------------------- |
|    1 | `isLit`        | The lights come on                                  | Lists in lists                     |
|    2 | `flip`         | A press switches the light you press                | `map`, making a new list           |
|    3 | `neighborsOf`  | The lights a press will switch get a ring           | Coordinates, objects               |
|    4 | `press`        | A press switches a whole plus of lights             | Loops, using your own functions    |
|    5 | `countLit`     | The Lights on counter works                         | Adding up                          |
|    6 | `isSolved`     | You can win, and Best keeps your fewest presses     | `true` and `false`                 |
|    7 | `randomPuzzle` | Every new game is a different puzzle                | Random numbers, repeating          |
|    8 | `chaseHint`    | The Hint button shows you what to press             | Loops in loops (the hard one)      |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse, touch and keyboard handling are already
  done and shared with the finished game in `src/games/lightsout/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/lightsout/game.ts`, so it passes however far a
  learner is.
- Good to talk about afterwards: the order of presses never matters, and
  pressing a light twice is the same as not pressing it. That's why a puzzle
  made by pressing random lights can always be solved.
- To start over, restore the `step*.ts` files from version control.
