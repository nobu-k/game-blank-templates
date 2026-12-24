# Classic games, step by step

Small classic games for learning to program. Each game comes twice: finished,
to play, and as a set of exercises in which you write its rules yourself, one
small function at a time, in a set order. The game runs from the very start,
and every function you finish makes it do something new. In SameGame, for
example, the all-red board gets its colors, then the tile under the mouse
lights up, then clicked tiles fall, then whole groups light up and vanish,
and so on until you have the whole game.

Every game exists in three languages:

| Folder | Language | Made with | Runs |
| --- | --- | --- | --- |
| [`web/`](web/README.md) | TypeScript | React and Vite | in the browser |
| [`python/`](python/README.md) | Python | pygame-ce | as a desktop program |
| [`rust/`](rust/README.md) | Rust | egui | as a desktop program |

The desktop versions run on Windows, macOS and Linux.

## The games

| Game | What you do | Steps | Web | Python | Rust |
| --- | --- | ---: | :-: | :-: | :-: |
| [Lights Out](web/learn/lightsout/README.md) | Pressing a light switches it and its neighbors. Switch them all off. | 8 | ✓ | ✓ | ✓ |
| [Echo](web/learn/echo/README.md) | Watch the pads light up, then play them back. Each round adds one more. | 7 | ✓ | ✓ | ✓ |
| [Tic-Tac-Toe](web/learn/tictactoe/README.md) | Get three in a row before the computer or a friend does. | 8 | ✓ | ✓ | ✓ |
| [Word Guess](web/learn/wordguess/README.md) | Find the hidden word one letter at a time, before all the balloons pop. | 9 | ✓ | ✓ | ✓ |
| [Memory](web/learn/memory/README.md) | Turn over two cards at a time and find all the pairs in as few turns as you can. | 10 | ✓ | ✓ | ✓ |
| [Code Breaker](web/learn/codebreaker/README.md) | Crack the hidden code of four colors. After each guess, markers tell you how close you came. | 10 | ✓ | ✓ | ✓ |
| [Towers](web/learn/towers/README.md) | Move the tower to the right peg, one disc at a time, never a disc on a smaller one. | 9 | ✓ | ✓ | ✓ |
| [15 Puzzle](web/learn/fifteen/README.md) | Slide the numbered tiles back into order, using the one empty space. | 9 | ✓ | ✓ | ✓ |
| [Peg Solitaire](web/learn/pegsolitaire/README.md) | Jump a peg over another to take it off the board. Leave just one. | 10 | ✓ | ✓ | ✓ |
| [Snake](web/learn/snake/README.md) | Steer the snake to the apples. Each one makes it longer, and faster. | 9 | ✓ | ✓ | ✓ |
| [Flood](web/learn/flood/README.md) | Pick colors to flood the board from the top-left corner. Fill it within the moves. | 9 | ✓ | ✓ | ✓ |
| [Maze](web/learn/maze/README.md) | Find the way from the top left to the flag. Every round has a new maze. | 9 | ✓ | ✓ | ✓ |
| [Four in a Row](web/learn/fourinarow/README.md) | Drop discs into the grid and line up four before the computer or a friend does. | 9 | ✓ | ✓ | ✓ |
| [Dots and Boxes](web/learn/dotsandboxes/README.md) | Take turns joining dots. Close a box to claim it and draw again: most boxes wins. | 11 | ✓ | ✓ | ✓ |
| [Five Dice](web/learn/fivedice/README.md) | Roll five dice up to three times a turn, then score them in one of 13 rows. | 10 | ✓ | ✓ | ✓ |
| [Minesweeper](web/learn/minesweeper/README.md) | Find the hidden mines. Each number tells how many touch its square. | 10 | ✓ | ✓ | ✓ |
| [Mancala](web/learn/mancala/README.md) | Sow stones around the board, one pit at a time. Land in your store to go again, and fill it the most. | 11 | ✓ | ✓ | ✓ |
| [SameGame](web/learn/samegame/README.md) | Remove groups of matching tiles. The bigger the group, the more points. | 13 | ✓ | ✓ | ✓ |
| [Sea Battle](web/learn/seabattle/README.md) | Hide your fleet and take turns firing at the computer's. Sink all its ships before it sinks yours. | 11 | ✓ | ✓ | ✓ |
| [Doubles](web/learn/doubles/README.md) | Slide the tiles so that equal numbers meet and double. Can you make 1024? | 10 | ✓ | ✓ | ✓ |
| [Twenty-One](web/learn/twentyone/README.md) | Draw cards to get closer to 21 than the dealer without going over, and win chips. | 10 | ✓ | ✓ | ✓ |
| [Reversi](web/learn/reversi/README.md) | Trap your opponent's discs between yours to flip them. Most discs wins. | 10 | ✓ | ✓ | ✓ |
| [Checkers](web/learn/checkers/README.md) | Move diagonally and jump over your opponent's pieces to take them. Reach the far side to crown a king. | 11 | ✓ | ✓ | ✓ |
| [Bricks](web/learn/bricks/README.md) | Bounce the ball off your paddle and break every brick in the wall. | 11 | ✓ | ✓ | ✓ |
| [Falling Blocks](web/learn/blocks/README.md) | Turn and move the falling pieces to fill whole rows before the pile reaches the top. | 12 | ✓ | ✓ | ✓ |
| [Sudoku](web/learn/sudoku/README.md) | Fill the grid so that every row, column and box holds the digits 1 to 9 once. | 11 | ✓ | ✓ | ✓ |
| [Nonogram](web/learn/nonogram/README.md) | Fill in squares so each row and column matches its numbers, and a picture appears. | 9 | ✓ | ✓ | ✓ |

## How the exercises work

- Each step is one file, numbered in order. A comment at the top explains the
  task, and below it is one function to fill in, under a `TODO` line.
- The function starts out too simple, not empty, so the game always runs.
  It just doesn't work properly yet.
- A panel beside the game shows the current step and the file to open, and
  checks your function: it calls it, and shows what it should return next to
  what yours returned.
- Save, and the game picks up your code by itself: the web page reloads,
  the Python window reloads it, and the Rust program rebuilds and restarts.
  The panel then says how your save went: a step that passes now gets a
  message you can't miss, and otherwise it says whether more or fewer checks
  pass than before, or whether nothing changed. When every check passes, it
  tells you what to try in the game, and moves on to the next step.
- New to something a step needs, such as `map` in TypeScript, list
  comprehensions in Python or iterators in Rust? The panel offers short,
  optional lessons on the parts of the language each step uses, each with a
  quiz. The panel also links to the list of them all.
- Stuck? Each step has a hint, and the finished functions are in each game's
  `game` file, under the same names.
- Mistakes are part of it: a crash, a function that never returns or a typo
  shows a message that points at your file, and the game starts again as
  soon as you fix it.

## Start

Web (needs Node.js 20 or newer):

```sh
cd web
npm install
npm run learn        # the exercises; npm run dev for the finished games
```

Python (needs Python 3.10 or newer):

```sh
cd python
python3 -m venv .venv
. .venv/bin/activate          # on Windows: .venv\Scripts\activate
pip install -r requirements.txt
python learn.py               # the exercises; python play.py for the finished games
```

Rust (needs Rust 1.91 or newer):

```sh
cd rust
cargo run -p samegame-learn   # the exercises for one game; cargo run for the finished games
```

## Adding a game

Each folder has an `ADDING_A_GAME.md` with the conventions: how to split a
game into steps, how to write the checks, and how the game must look and
play. Build the web version first; the Python and Rust versions follow its
steps.
