# Build Five Dice yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Five Dice, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/fivedice/game.ts`](../../src/games/fivedice/game.ts), under the same name.

## The steps

| Step | Function      | What the game does once it works                   | What you practice                       |
| ---: | ------------- | -------------------------------------------------- | --------------------------------------- |
|    1 | `rollDice`    | The dice roll, and the ones you keep stay put      | Random whole numbers, `map`             |
|    2 | `countFaces`  | The tray spots three, four and five of a kind      | Counting into a list                    |
|    3 | `sumOfDice`   | Chance scores what the dice add up to              | Adding up in a loop                     |
|    4 | `upperScore`  | Ones to Sixes score                                | Using your own function                 |
|    5 | `hasOfAKind`  | Four of a kind counts as three of a kind too       | Searching, stopping early               |
|    6 | `isFullHouse` | The tray spots a full house                        | `includes` and `&&`                     |
|    7 | `longestRun`  | The tray spots straights                           | Two counters in one loop (the hard one) |
|    8 | `scoreFor`    | The whole sheet scores                             | Many conditions, combining your steps   |
|    9 | `upperBonus`  | The 35-point bonus has to be earned                | Objects, missing values and `??`        |
|   10 | `totalScore`  | The score adds up, and Best remembers your highest | Adding up an object                     |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- Until step 1 the dice tumble but always land on five 1s.
- The tray under the dice names what the dice make. That's how steps 2, 5, 6
  and 7 show in the game before `scoreFor` in step 8 uses them. Until step 5,
  `hasOfAKind` only finds exactly n of a kind.
- Until step 9 everybody gets the bonus, and until step 10 the score stays 0,
  so no best score is saved before the rules are complete.
- The page, the drawing of the dice and the score sheet are already done and
  shared with the finished game in `src/games/fivedice/`. `npm run dev`
  starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks
  on the solutions in `src/games/fivedice/game.ts`, so it passes however far
  a learner is.
- To start over, restore the `step*.ts` files from version control.
