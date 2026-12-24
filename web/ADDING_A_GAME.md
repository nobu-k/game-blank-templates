# Adding a game

Every game here comes in two forms: the finished game (`npm run dev`), and a
set of exercises in which learners write its rules one function at a time
(`npm run learn`). SameGame is the reference: when in doubt, do what it does.

## Files

A game called `<id>` (lowercase letters only, such as `snake`) has two folders.

`src/games/<id>/`, the finished game:

| File | What goes in it |
| --- | --- |
| `meta.tsx` | `export const meta: GameMeta`: title, one-sentence blurb, order on the home page, a 64 × 64 SVG icon and `load: () => import('./App.tsx')`. This is all it takes to appear on the home page. |
| `types.ts` | Types and constants. No logic. |
| `game.ts` | **Only** the functions learners write, in step order, each with a doc comment. Every export is one step. These are also the solutions. |
| other `.ts` | Code that puts those functions together (a reducer, starting a game). It imports them from `./game.ts`. |
| `App.tsx` and other components | The page. Anything that calls a step function imports it from `./game.ts`. |
| `<id>.css` | Styles, all nested inside `.<id> { … }`, imported by `App.tsx`. `@keyframes` can't be nested: put them at the top level, named `<id>-…`. |
| `*.test.ts` | Tests for the code that isn't a step: reducers, setup, a whole game played through. |

`learn/<id>/`, the exercises:

| File | What goes in it |
| --- | --- |
| `stepNN-<functionName>.ts` | One per function in `game.ts`, numbered from 01. A comment explaining the task, then the function with a **starter** body (see below) under a `// TODO:` line. |
| `game.ts` | Re-exports every step, then `import.meta.hot?.accept(() => location.reload())`. |
| `steps.ts` | `export const steps: Step<Game>[]`, one per function, in order: goal, hint, what to try once it works, and the checks. |
| `README.md` | A table of the steps: function, what the game does once it works, what it practices. |

How learning mode swaps in the learner's code: `learn/vite.config.ts` makes
every import of `'./game.ts'` from a file directly inside `src/games/<id>/`
load `learn/<id>/game.ts` instead. So import step functions only that way,
never from a subfolder or by another path. The swap applies to every file in
that folder, `meta.tsx` and helpers for the checks included: those must not
import `./game.ts`, or the home-page icon and the check drawings would run on
the learner's code.

After a save reloads the page, the guide compares the results with the
ones from before (kept in `sessionStorage`, see `learn/feedback.ts`) and
says what changed: steps that pass now, more or fewer passing checks, or a
step that stopped passing. A game needs nothing for that.

When a step crashes in learning mode, React also logs "The above error
occurred in <App>" to the console. That is expected: the crash notice shows
the same error.

`learn/steps.test.ts` runs every check of every game against the finished
functions, and checks that each `game.ts` export has exactly one step and file.

## Designing the steps

This is the part that matters most.

- **The game runs at every step.** A starter is a version that is too simple,
  not an empty one: `return 0`, `return board`, `return []`, or a naive
  version that later steps improve, as SameGame's `groupAt` starter returns
  only the tile and its direct neighbors. It must never throw or hang.
- **Every step changes what you see or can do.** The `tryIt` text says what
  to look for. If a function makes no visible difference on its own, merge it
  into another step, or make an earlier starter use it so it shows. Or let
  the page preview its result: Mancala rings the pits `nextPit` would sow
  into, and Dots and Boxes marks the boxes `boxesOf` returns, before any
  later step uses them.
- **One small idea per step**, usually 1 to 6 lines, never more than about 12.
  Start with the easiest; give the hardest one a numbered plan in its comment.
- **Steps only use earlier steps.** A step file imports earlier step files
  directly (`import { tileAt } from './step02-tileAt.ts'`).
- **8 to 13 steps** for most games; a beginner game may have 6.
- **Nothing random inside a step function** unless it takes `random: () => number = Math.random`
  as a parameter, so checks can pass a fixed one. Same for time: take the
  elapsed seconds as a parameter.
- **Pure functions.** Return new values; never change the arguments. Where a
  learner could easily mutate (splice, push, sort in place), add a check that
  the input is unchanged afterwards.

## Checks

- 2 to 5 per step. Each starter fails at least one; the finished function
  passes all.
- Call step functions from the reducer or while rendering, never straight
  from an event handler: only then does a learner's crash reach the crash
  notice.
- Checks for a search or a recursive step use small or nearly full inputs:
  every check runs when the page loads, so a learner's search without a
  limit must fail a check quickly, not freeze the page.
- Give each call its own copy of a test board. A learner's function that
  changes its input would otherwise spoil the checks after it, in confusing
  ways.
- `check(call, run, expected, describe, context)` from `learn/check.ts`.
  `call` is the code as the learner would write it. `expected` is a string,
  and `describe` turns the result into a string the same way, so the guide
  can show "should be" and "your result" side by side.
- Describe results in a way people can read: draw boards as text, list cells
  as `{ col: 1, row: 2 }`, sort lists whose order doesn't matter.
- Use `context` to show what the call is about, such as the board drawing.
- Cover the edges a learner will miss: off the board, empty input, the last
  row or column.

## Quizzes on the basics

Learning mode has short, optional lessons on the parts of JavaScript the steps
use, such as `map`, `filter`, loops, `?.` and spread, each with a
playground and a quiz (`learn/lessons/lessons.ts`). The guide offers each
step the lessons that fit it: `learn/lessons/uses.ts` matches every lesson's
patterns against the body of the finished function in
`src/games/<id>/game.ts` and against the step's `hint`. So a new game gets
its lessons by itself. But:

- When a step needs a JavaScript feature that no lesson covers, add a lesson
  instead of explaining the feature at length in the hint. A lesson has a
  short explanation, an example for the playground, 3 to 6 questions, and
  the patterns that find it. Put each question's right choice first; the
  quiz mixes them up.
- `learn/lessons/lessons.test.ts` runs the code of every question, and checks
  that the right choice is exactly what it gives (written as `show()` writes
  values, or `'an error'` for a crash) and that no other choice is. It also
  checks that every lesson is offered by at least one step.
- Write quiz code without semicolons, and never start a line with `(`, `[` or
  a backtick: such a line joins the one before it.

## Writing for learners

The audience knows a little JavaScript: variables, `if`, loops, functions,
arrays. Explain anything beyond that in the step comment or the hint.

- Step comment: `Step N: <what it does, in a few words>`, then what the
  function gets, what it returns, and a small text diagram where it helps.
  Say what the game currently does wrong because of the starter.
- Plain words, short sentences, "you". Name things the way the game shows
  them. No "simply" or "just".
- `goal`: one sentence. `hint`: the method or the one JavaScript feature
  they need, without the full answer. `tryIt`: what to do in the game now.

## The page

- Use the shared pieces from `src/shared/base.css`: `main.game.<id>` with a
  `header.game-top` (an `h1` and `dl.stats` of `div.stat`), `.board-frame`,
  `.readout`, `.result` (over the board when a game ends), `.controls`,
  `.actions`, `button.primary`, and `fieldset.segmented` for choices.
- Colors come from the variables in `base.css` (`--red`, `--red-ink`, …,
  `--board`, `--accent`). Light and dark themes both have to work.
- Colour is never the only cue: pieces also differ in shape or symbol.
- Fits a 1280 × 800 window without scrolling, and works from 320 px wide up,
  with no sideways scrolling. Touch works: tap, or on-screen buttons for games
  played with keys.
- Keyboard play where it makes sense, visible focus, and a `role="status"`
  line (`.readout`) for what just happened. If the game listens for keys on
  the whole page, move the focus to the board after a button click, or Space
  presses that button again.
- The guide panel is narrow: drawings in a check's context, expected or
  result text wider than about 32 characters wrap there.
- Saved values (best scores, options): `load` and `save` from
  `src/shared/storage.ts`, under keys `classic-games.<id>.<name>`, such as
  `classic-games.<id>.best`. Learning mode runs on another port, so it keeps
  its own.
- `.result` appears after 500 ms so a last click can't land on its button;
  set `--result-delay` on it for another delay. `.visually-hidden` hides text
  that only screen readers need.
- Games that move by themselves: keep the whole state in one value, advance
  it with a pure function of (state, seconds), and drive it with
  `useAnimationFrame` from `src/shared/`. Pause when the game ends, and offer
  a pause key. Starters must not freeze the loop. When things move fast and
  collide, advance them in small fixed sub-steps inside that function (Bricks
  uses 1/480 s, with a frame capped at 0.1 s), so nothing passes through.
- To word things for fingers ("tap") or show touch controls, use
  `useIsTouchScreen()` from `src/shared/`.
- Learning mode runs every check when the page loads, so no step function may
  loop without a fixed limit: draw from a list rather than retrying random
  picks until one fits.
- No new npm packages.

## Before you finish

```sh
npx tsc -p learn --noEmit && npx tsc -b && npm run lint && npm test && npm run build
npm run check:starters    # every step file still holds a starter that fails a check
```

Then play it in a browser, both ways:

1. `npm run dev`: play the finished game to the end, with mouse, keyboard
   and touch, in light and dark, at 1280 × 800 and at 375 × 667.
2. `npm run learn`: in a copy, fill in the steps one at a time with real
   solutions. After each save the page reloads, the guide says the step
   passed and moves to the next one, and the game does what that step's
   `tryIt` promises. Open the lessons the guide offers: they should fit the
   step. Then check that
   a typical mistake (a crash, a missing return) gives a clear message.
