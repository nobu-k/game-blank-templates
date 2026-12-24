# Build Twenty-One yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Twenty-One, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/twentyone/game.ts`](../../src/games/twentyone/game.ts), under the same name.

## The steps

| Step | Function          | What the game does once it works                      | What you practice                      |
| ---: | ----------------- | ----------------------------------------------------- | -------------------------------------- |
|    1 | `newDeck`         | The deck has all 52 cards instead of four aces        | A loop inside a loop, objects          |
|    2 | `cardLabel`       | Aces, jacks, queens and kings show A, J, Q and K      | `if` and `return`, strings             |
|    3 | `shuffle`         | Every round deals different cards                     | Swapping, counting down (the hard one) |
|    4 | `cardValue`       | J, Q and K count 10 in the totals                     | `Math.min`                             |
|    5 | `handValue`       | An ace counts 11 when that's better                   | Adding up, a rule with an exception    |
|    6 | `isBust`          | Going over 21 ends the round                          | Returning a comparison                 |
|    7 | `isNatural`       | Twenty-one in two cards ends the round at once        | `&&`                                   |
|    8 | `dealerShouldHit` | The dealer draws until reaching 17                    | Following a fixed rule                 |
|    9 | `outcome`         | The table says who won                                | Checks in the right order              |
|   10 | `payout`          | You win and lose chips, and the game can end          | Choosing by a string, rounding down    |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- Until step 3 the deck isn't shuffled, so every round deals the same cards in
  the same order. That makes steps 1 and 2 easy to try out.
- Until step 9 every round ends in a push, and until step 10 the chips never
  change, so nobody can lose before the rules are complete.
- The page, the drawing of the cards, the dealing and the dealer's pace are
  already done and shared with the finished game in `src/games/twentyone/`.
  `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks
  on the solutions in `src/games/twentyone/game.ts`, so it passes however far
  a learner is.
- To start over, restore the `step*.ts` files from version control.
