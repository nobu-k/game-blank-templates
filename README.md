# SameGame

The classic tile-clearing puzzle, built with React, TypeScript and Vite.

## Run it

```sh
npm install
npm run dev
```

| Command         | What it does                        |
| --------------- | ----------------------------------- |
| `npm run dev`   | Start the dev server                |
| `npm run learn` | Start the exercises (see below)     |
| `npm run build` | Type-check and build into `dist/`   |
| `npm test`      | Run the unit tests                  |
| `npm run lint`  | Lint with oxlint                    |

## Build it yourself

`learn/` turns this game into 13 small programming exercises. You write one
function at a time, and the game comes to life step by step. Start with
[`learn/README.md`](learn/README.md).

## Rules

- Remove any group of two or more tiles of the same color that touch along an edge.
- Tiles above a gap fall down, and empty columns close up to the left.
- A group of *n* tiles scores (n − 2)², so one big group beats several small ones.
- Clearing the whole board adds 1,000 points.
- The game ends when no group is left. The best score is kept per number of colors.

## Controls

| Input    | Select         | Remove           |
| -------- | -------------- | ---------------- |
| Mouse    | Hover          | Click            |
| Touch    | Tap            | Tap again        |
| Keyboard | Arrow keys     | Enter or Space   |

Ctrl+Z (or ⌘Z) undoes a move while the board has focus.

## Code

- `src/types.ts`: the shape of the data, and the board size, which `.tile` and `.board` in `src/index.css` repeat
- `src/game.ts`: the rules, as small pure functions. They are also the solutions to the exercises.
- `src/gameState.ts`: combines them into a game with a score, undo, restart and best scores
- `src/Board.tsx`: drawing, animation and input
- `src/App.tsx`: the page around the board
- `learn/`: the exercises
