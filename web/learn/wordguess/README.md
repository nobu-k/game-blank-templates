# Build Word Guess yourself

You write 9 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Word Guess, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/wordguess/game.ts`](../../src/games/wordguess/game.ts), under the same name.

## The steps

| Step | Function       | What the game does once it works                        | What you practice                 |
| ---: | -------------- | ------------------------------------------------------- | --------------------------------- |
|    1 | `maskedWord`   | Letters you guess show up in the word                   | Loops over a string, `includes`   |
|    2 | `letterForKey` | You can type letters on your keyboard                   | Strings, `null`, `&&`             |
|    3 | `isMiss`       | Wrong letters are listed, and the game says no to them  | `!`                               |
|    4 | `missesLeft`   | A balloon pops for every wrong letter, and you can lose | Counting with your own function   |
|    5 | `addGuess`     | A letter you tried before costs nothing                 | New lists instead of `push`       |
|    6 | `letterState`  | Keys turn green or get crossed out                      | More than one `return`            |
|    7 | `isWon`        | You can win                                             | Using an earlier step             |
|    8 | `pickWord`     | Every game has a new word and clue                      | Random positions in a list        |
|    9 | `streakAfter`  | Streak and Best count your wins in a row                | Objects, `Math.max`               |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- Until step 8, every game has the same word, BANANA. That makes the early
  steps quick to try out: guess A first to see it in three places.
- The page, the balloons, the keys and the mouse and keyboard handling are
  already done and shared with the finished game in `src/games/wordguess/`.
  `npm run dev` starts that one. The words and their clues are in
  `src/games/wordguess/words.ts`.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks
  on the solutions in `src/games/wordguess/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
