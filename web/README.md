# Classic games for the browser

Built with React, TypeScript and Vite.

## Run it

```sh
npm install
npm run dev       # the games: open the address it prints
npm run learn     # the exercises
```

| Command         | What it does                                  |
| --------------- | --------------------------------------------- |
| `npm run dev`   | Start the games                               |
| `npm run learn` | Start the exercises (on another port)         |
| `npm run build` | Type-check and build into `dist/`             |
| `npm test`      | Run the tests, including every exercise check |
| `npm run lint`  | Lint with oxlint                              |

## Build the games yourself

`npm run learn` opens the same games, running on your code instead of the
finished code. Pick a game; the panel beside it says which file to open.

Each game's exercises are in `learn/<game>/`, one file per step, numbered in
the order to write them: `learn/samegame/step01-randomColor.ts` first. Each
file explains its task in a comment, and holds a function to fill in under a
`// TODO:` line. The function starts out too simple, so the game runs from
the start but doesn't work properly yet.

Save the file and the page reloads with your code. The panel runs checks on
your function: what it should return, and what yours returned. When they all
pass, it says what to try in the game, which now does something new, and
moves on to the next step. Stuck? Open the hint. The finished functions are
in `src/games/<game>/game.ts`, under the same names. Each game's
`learn/<game>/README.md` lists its steps.

## How it's organized

- `src/games/<game>/`: one game each. `meta.tsx` puts it on the home page;
  `game.ts` holds only the functions learners write.
- `src/shared/`: the styles, storage and animation helpers every game uses.
- `learn/`: learning mode. Its Vite config makes each game import
  `learn/<game>/game.ts` (the learner's functions) instead of its own
  `game.ts`; `Guide.tsx` is the panel with the checks.

To add a game, see [ADDING_A_GAME.md](ADDING_A_GAME.md).
