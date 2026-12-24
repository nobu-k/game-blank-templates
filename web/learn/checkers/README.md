# Build Checkers yourself

You write 11 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Checkers, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/checkers/game.ts`](../../src/games/checkers/game.ts), under the
same name.

## The steps

| Step | Function            | What the game does once it works                    | What you practice                      |
| ---: | ------------------- | --------------------------------------------------- | -------------------------------------- |
|    1 | `isDarkSquare`      | The board turns into a checkerboard                 | Remainders with `%`, edges of the board |
|    2 | `startBoard`        | Twelve pieces each appear                           | Building a list of lists in loops      |
|    3 | `pieceAt`           | You can pick up your pieces                         | Lists in lists, `?.` and `??`          |
|    4 | `forwardDirections` | Arrows show which way a picked piece may go         | Objects, lists of directions           |
|    5 | `simpleMoves`       | Pieces move, and the computer answers               | Loops that build a list                |
|    6 | `jumpsFrom`         | Pieces jump over the other player's pieces          | Combining conditions                   |
|    7 | `applyMove`         | Jumped pieces come off, and kings are crowned       | Changing a copy, not the original      |
|    8 | `legalMoves`        | When you can jump, you must                         | Keeping two lists apart                |
|    9 | `winner`            | The game ends when a player can't move              | Using your own functions               |
|   10 | `countPieces`       | The piece counts at the top work                    | Counting with an object                |
|   11 | `chooseMove`        | Medium looks one move ahead (the hard one)          | Searching for the best, with ties      |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the rule that a piece goes on jumping, Easy, and the
  mouse, touch and keyboard handling are already done and shared with the
  finished game in `src/games/checkers/`. `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/checkers/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
