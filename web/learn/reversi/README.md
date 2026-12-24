# Build Reversi yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Reversi, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/reversi/game.ts`](../../src/games/reversi/game.ts), under the
same name.

## The steps

| Step | Function           | What the game does once it works                 | What you practice                    |
| ---: | ------------------ | ------------------------------------------------ | ------------------------------------ |
|    1 | `pieceAt`          | The four discs in the middle appear              | Lists in lists, `?.` and `??`        |
|    2 | `nextCell`         | The arrow keys move a cursor over the board      | Objects, coordinates                 |
|    3 | `placeDiscs`       | Clicks put discs on the board                    | Copying a list of lists              |
|    4 | `flipsInDirection` | Discs flip, in lines to the right of the new one | Loops that stop early (the hard one) |
|    5 | `flipsFor`         | Discs flip in all eight directions               | Looping over a list of directions    |
|    6 | `legalMoves`       | Only real moves are marked and allowed           | Combining conditions                 |
|    7 | `countDiscs`       | The disc counts at the top work                  | Counting with an object              |
|    8 | `nextPlayer`       | Players pass, and the game ends with a winner    | Deciding in order                    |
|    9 | `mostFlips`        | Medium flips as many discs as it can             | Finding the best in a list           |
|   10 | `squareValue`      | Hard grabs the corners                           | Conditions with `&&` and `\|\|`       |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the computer's levels and the mouse, touch and
  keyboard handling are already done and shared with the finished game in
  `src/games/reversi/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/reversi/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
