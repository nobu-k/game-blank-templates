# Build Mancala yourself

You write 11 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Mancala, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/mancala/game.ts`](../../src/games/mancala/game.ts), under the
same name.

## The board

The board is a list of 14 numbers: the stones in each pit and store. Stones
go round counter-clockwise, and so do the numbers:

```
        12  11  10   9   8   7      purple's pits
    13                           6
         0   1   2   3   4   5      green's pits
```

Green's store is 6, on the right, and purple's is 13, on the left.

## The steps

| Step | Function      | What the game does once it works                                | What you practice                   |
| ---: | ------------- | --------------------------------------------------------------- | ----------------------------------- |
|    1 | `pitsOf`      | Your pits light up, and you and the computer can pick one       | `for` loops, `push`                 |
|    2 | `storeOf`     | Each store has its owner, and each number at the top counts one | `if`, the `? :` operator            |
|    3 | `nextPit`     | Pointing at a pit shows where its stones will go                | Going round: wrapping and skipping  |
|    4 | `sow`         | The stones go round one at a time                               | Copying a list, returning an object |
|    5 | `isExtraTurn` | Your last stone in your store gives you another turn            | Returning a comparison              |
|    6 | `oppositePit` | Pointing at a pit shows the stones a capture would take         | Finding a rule in numbers           |
|    7 | `capture`     | Landing in an empty pit of yours takes the stones across        | `includes`, combining tests         |
|    8 | `isOver`      | The game ends when one side runs out of stones                  | `every`, `\|\|`                     |
|    9 | `sweep`       | The stones left at the end go to their owner's store            | Loops inside loops                  |
|   10 | `winner`      | The game says who won                                           | Comparing, `null`                   |
|   11 | `chooseMove`  | Medium goes for extra turns and captures                        | `filter`, choosing between lists    |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The page, the drawing, the sowing animation, the computer's levels and the
  mouse, touch and keyboard handling are already done and shared with the
  finished game in `src/games/mancala/`. `npm run dev` starts that one.
- The animation calls `sow` with one stone, then two, and so on, so it shows
  each stone landing just where the learner's `sow` puts it.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/mancala/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
