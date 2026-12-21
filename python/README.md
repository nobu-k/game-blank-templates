# Classic games in Python

The same games as the web version, as desktop programs made with
[pygame-ce](https://pyga.me/). They run on Windows, macOS and Linux.

## Set up

You need Python 3.10 or newer. In this folder:

```sh
python3 -m venv .venv
. .venv/bin/activate          # on Windows: .venv\Scripts\activate
pip install -r requirements.txt
```

(On Debian and Ubuntu, `python3 -m venv` needs the `python3-venv` package.)

## Play

```sh
python play.py               # pick a game from the list
python play.py samegame      # or open one directly
```

## Build the games yourself

```sh
python learn.py              # the list, with your progress in each game
python learn.py samegame     # open one directly
```

Each game is a set of small functions in `learn/<game>/`, one file per step,
numbered in the order to write them. They start out too simple, so the game
runs from the start but doesn't work properly yet.

The panel beside the game says which file to open. Write the function and
save: the window notices, checks your code, and restarts the game with it.
When every check passes, the panel says what to try in the game, and moves on
to the next step. Stuck? Open the hint. Every solution is in
`games/<game>/game.py`, under the same name.

No window? `python learn.py samegame --check` shows the same in the terminal.

## Test

```sh
python -m pytest
```

This runs every check of every step on the finished functions, so it passes
however far you've got.

## How it's organized

- `games/<game>/`: the finished game. `game.py` holds only the functions
  learners write; `app.py` draws the game and handles input; `__init__.py`
  has its `META` (title, blurb, place in the list, icon).
- `learn/<game>/`: the exercises. `stepNN_*.py` are the files learners edit,
  `steps.py` the goal, hint and checks of each step, and `__init__.py` gathers
  the learner's functions.
- `games/shared/`: colors, drawing helpers, the checks, the guide panel, and
  the runner, which shows the list, opens games and reloads learners' code.

To add a game, see [ADDING_A_GAME.md](ADDING_A_GAME.md).
