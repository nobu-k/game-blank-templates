# Build Echo yourself

You write 7 small functions, one at a time. After each one, the game can do
something new. It is one of the easiest games here, and a good first one: each
function is only a few lines long.

Echo is a memory game. Four pads light up one after the other, each with its
own note. You press them back in the same order, and each round adds a pad.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Echo, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/echo/game.ts`](../../src/games/echo/game.ts), under the same name.

## The steps

| Step | Function          | What the game does once it works                | What you practice                        |
| ---: | ----------------- | ----------------------------------------------- | ---------------------------------------- |
|    1 | `padForKey`       | Keys 1 to 4 and the arrow keys press the pads   | `if`, `\|\|`, `null`                     |
|    2 | `isRoundComplete` | A round ends, and the next one has one more pad | `length`, comparing with `===`           |
|    3 | `extendSequence`  | Each round adds a random pad                    | Random numbers, `Math.floor`             |
|    4 | `isCorrectSoFar`  | A wrong pad ends the game                       | `for` loops over two lists               |
|    5 | `litPadAt`        | The game plays the whole sequence               | Time as a place in a list (the hard one) |
|    6 | `speedFor`        | Each round plays a little faster                | Turning a formula into code              |
|    7 | `bestAfter`       | Best keeps your highest score                   | `Math.max`                               |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Until step 5, the game only lights up the newest pad of the sequence:
  a harder game, but a real one.
- The page, the drawing, the sound and the mouse, touch and keyboard handling
  are already done and shared with the finished game in `src/games/echo/`.
  `npm run dev` starts that one.
- The game keeps everything in one state value and moves it on with a pure
  function of the state and the seconds that passed (`advance` in
  `gameState.ts`), and `litPadAt` works out what to show from the time
  alone. No timers start or stop anything. That's worth a look once the steps
  are done.
- The notes come from the browser's Web Audio API (`sound.ts`): an
  oscillator for each pad, no sound files.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/echo/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
