# Build Maze yourself

You write 9 small functions, one at a time. After each one, the game can do
something new. By the end, every round carves a new maze, and the game can
find the way out of it for you.

## Start

```sh
npm install
npm run learn
```

Open the address it prints, pick Maze, and put your editor next to the
browser. Then repeat:

1. The panel beside the game says which file to open. It's always the next number.
2. Read the comment at the top of the file, write the function and save.
3. The page reloads, checks your function and tells you how it went. When every
   check passes, play with what's new and go on to the next file.

New to something a step needs, such as `map` or `filter`? The panel links to a
short lesson with a quiz about it.

Stuck? Open the hint in the panel. Still stuck? Every solution is in
[`src/games/maze/game.ts`](../../src/games/maze/game.ts), under the same name.

## The steps

| Step | Function             | What the game does once it works                     | What you practice                         |
| ---: | -------------------- | ---------------------------------------------------- | ----------------------------------------- |
|    1 | `neighbor`           | The arrow keys move you, through walls and all       | `if`, making objects                      |
|    2 | `directionTo`        | Clicking or tapping a square next to you steps there | Loops, comparing objects                  |
|    3 | `isInside`           | You can't walk off the maze anymore                  | Conditions with `&&`                      |
|    4 | `canStep`            | Walls stop you                                       | Lists in lists, `object[name]`            |
|    5 | `isAtExit`           | Reaching the flag wins, and Best keeps your time     | Comparing numbers                         |
|    6 | `unvisitedNeighbors` | Arrows point to the squares you haven't been to      | `map` and `filter`                        |
|    7 | `removeWall`         | The digger knocks down walls as it carves            | Copying instead of changing               |
|    8 | `carveMaze`          | Every round has a new random maze                    | Depth-first search, stacks (the hard one) |
|    9 | `shortestWay`        | Show way leads you to the flag                       | Breadth-first search, queues              |

## For teachers

- The steps start out too simple rather than empty, so the game runs at every
  point. Until step 8, every round has the same winding maze. Each step uses
  only functions from earlier steps.
- Steps 8 and 9 are the two classic ways to search a grid: depth-first with a
  stack, and breadth-first with a queue. The carving at the start of each round
  shows the stack: the red squares lead from the start to the digger.
- The page, the drawing, the timing and the keyboard and touch handling are
  already done and shared with the finished game in `src/games/maze/`.
- `steps.ts` holds the goals, hints and checks. `npm test` runs those checks on
  the solutions in `src/games/maze/game.ts`, so it passes however far a
  learner is.
- To start over, restore the `step*.ts` files from version control.
