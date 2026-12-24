# Build Peg Solitaire yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Peg Solitaire, and put your editor next to
the browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/pegsolitaire/game.ts`](../../src/games/pegsolitaire/game.ts),
under the same name.

## The steps

| Step | Function      | What the game does once it works          | What you practice                     |
| ---: | ------------- | ----------------------------------------- | ------------------------------------- |
|    1 | `isOnBoard`   | The square board becomes a cross          | `&&` and `\|\|`                         |
|    2 | `pegAt`       | The pegs appear                           | Lists in lists, `undefined`           |
|    3 | `middleOf`    | The peg a jump would take gets a cross    | Coordinates, objects                  |
|    4 | `canJump`     | Pegs move only by real jumps              | Putting rules together (the hard one) |
|    5 | `jump`        | The peg you jump over comes off the board | Copying before changing               |
|    6 | `jumpsFrom`   | The holes a peg can jump to light up      | `filter`, using your own functions    |
|    7 | `pegsLeft`    | The Pegs counter works                    | Adding up                             |
|    8 | `anyJumpLeft` | The game ends and remembers your best     | Loops in loops, stopping early        |
|    9 | `ratingFor`   | A finished game gets a rating             | `if` after `if`                       |
|   10 | `undo`        | Undo takes jumps back, all the way        | New lists instead of changed ones     |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing and the mouse, touch, drag and keyboard handling are
  already done and shared with the finished game in `src/games/pegsolitaire/`.
  `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/pegsolitaire/game.ts`, so it passes however far a
  learner is.
- Good to talk about afterwards: every jump takes exactly one peg, so a game
  that ends with one peg always takes 31 jumps. What changes is which jumps,
  and in which order.
- To start over, restore the `step*.ts` files from version control.
