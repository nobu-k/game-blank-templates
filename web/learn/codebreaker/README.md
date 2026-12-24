# Build Code Breaker yourself

You write 10 small functions, one at a time. After each one, the game can do
something new.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Code Breaker, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/codebreaker/game.ts`](../../src/games/codebreaker/game.ts), under
the same name.

## The steps

| Step | Function        | What the game does once it works                        | What you practice                              |
| ---: | --------------- | ------------------------------------------------------- | ---------------------------------------------- |
|    1 | `addPeg`        | Picking a color puts a peg in the row, four at most     | Conditions, making a new list                  |
|    2 | `removePeg`     | Backspace takes the last peg back                       | `slice`                                        |
|    3 | `isComplete`    | A full row can be checked, and the next row opens       | Comparing lengths                              |
|    4 | `randomCode`    | Every game hides a new code instead of four reds        | Loops, `push`, random whole numbers            |
|    5 | `exactMatches`  | Dots show the pegs in the right place                   | Comparing two lists place by place             |
|    6 | `colorCounts`   | Rings show right colors in the wrong place, too many    | Counting with a list of counters               |
|    7 | `answer`        | Repeated colors are counted right                       | Putting your functions together (the hard one) |
|    8 | `isSolved`      | Cracking the code wins, and the best game is remembered | Objects                                        |
|    9 | `allCodes`      | The Possible number shows all 1,296 codes               | Loops inside loops                             |
|   10 | `stillPossible` | The Possible number drops with every answer             | `filter`, `every`                              |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Each step uses only functions from earlier steps.
- The hidden code is four reds until step 4, and Give up shows it, so steps 1
  to 4 can be tried without knowing anything about the answers yet.
- Until step 7, the answer gives a ring to every peg whose color is anywhere in
  the code. Guessing four pegs of one color shows the mistake, and step 7 fixes
  it: that's the rule the whole game rests on.
- The Possible number (steps 9 and 10) is off unless you choose Show under the
  board. It counts the codes that fit every answer so far.
- The page, the drawing and the mouse, touch and keyboard handling are already
  done and shared with the finished game in `src/games/codebreaker/`.
  `npm run dev` starts that one.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks
  on the solutions in `src/games/codebreaker/game.ts`, so it passes however far
  a learner is.
- To start over, restore the `step*.ts` files from version control.
