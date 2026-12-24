# Classic games in Rust

The same games as the web and Python versions, as desktop programs made with
[egui](https://github.com/emilk/egui). They run on Windows, macOS and Linux;
the learning mode's automatic rebuild is tested on Linux.

## Set up

Install Rust 1.91 or newer from <https://rustup.rs>. On Linux you may also
need the development packages for X11 or Wayland and OpenGL, which most
desktops already have. The first build downloads and compiles the libraries
and takes a minute or two; after that it's quick.

## Play

In this folder:

```sh
cargo run                    # pick a game from the list
cargo run -- samegame        # or open one directly
```

Above the games, **Quizzes on the basics** opens short lessons on the parts of
Rust the games are made of, such as `.map()`, `.filter()`, loops and
`Option`. Each one explains a thing with an example and asks a few questions.
They are all optional.

## Build the games yourself

Each game has its own learning crate in `learn/<game>/`:

```sh
cargo run -p samegame-learn
```

The game's rules are small functions in `learn/<game>/src/`, one file per
step, numbered in the order to write them. They start out too simple, so the
game runs from the start but doesn't work properly yet.

The panel beside the game says which file to open. Write the function and
save: the program notices, rebuilds itself with your code, checks it and
starts again. If your code doesn't compile, the panel shows Rust's error
message instead. When every check passes, the panel says what to try in the
game, and moves on to the next step. Stuck? Open the hint. Every solution is
in `games/<game>/src/game.rs`, under the same name.

After each save, a message over the game says what changed: a step passed,
more checks pass (or fewer), a step that passed stopped passing, or nothing
changed. The panel says the same at the top, with a bar for the checks
(green for the ones that pass) and how long ago they ran. When a step passes,
a green card says so and what to try in the game.

Under each step, **Useful here** has a button for each lesson that helps
with it: the ones about what the finished function uses. The link at the
bottom of the panel opens the list of all of them. A lesson you got all
right gets a ✓ on its button and in the list.

No window? `cargo run -p samegame-learn -- --check` shows the same in the terminal.

| Game | Learn with | Steps |
| --- | --- | ---: |
| Lights Out | `cargo run -p lightsout-learn` | 8 |
| Echo | `cargo run -p echo-learn` | 7 |
| Tic-Tac-Toe | `cargo run -p tictactoe-learn` | 8 |
| Word Guess | `cargo run -p wordguess-learn` | 9 |
| Memory | `cargo run -p memory-learn` | 10 |
| Code Breaker | `cargo run -p codebreaker-learn` | 10 |
| Towers | `cargo run -p towers-learn` | 9 |
| 15 Puzzle | `cargo run -p fifteen-learn` | 9 |
| Peg Solitaire | `cargo run -p pegsolitaire-learn` | 10 |
| Snake | `cargo run -p snake-learn` | 9 |
| Flood | `cargo run -p flood-learn` | 9 |
| Maze | `cargo run -p maze-learn` | 9 |
| Four in a Row | `cargo run -p fourinarow-learn` | 9 |
| Dots and Boxes | `cargo run -p dotsandboxes-learn` | 11 |
| Five Dice | `cargo run -p fivedice-learn` | 10 |
| Minesweeper | `cargo run -p minesweeper-learn` | 10 |
| Mancala | `cargo run -p mancala-learn` | 11 |
| SameGame | `cargo run -p samegame-learn` | 13 |
| Sea Battle | `cargo run -p seabattle-learn` | 11 |
| Doubles | `cargo run -p doubles-learn` | 10 |
| Twenty-One | `cargo run -p twentyone-learn` | 10 |
| Reversi | `cargo run -p reversi-learn` | 10 |
| Checkers | `cargo run -p checkers-learn` | 11 |
| Bricks | `cargo run -p bricks-learn` | 11 |
| Falling Blocks | `cargo run -p blocks-learn` | 12 |
| Sudoku | `cargo run -p sudoku-learn` | 11 |
| Nonogram | `cargo run -p nonogram-learn` | 9 |

## Test

```sh
cargo test --workspace
```

This checks every step on the finished functions and plays each game through
its window, without showing it. It also runs every piece of code in the
lessons, so each right answer really is what the code gives.

## How it's organized

- `games/<game>/`: the finished game, a library. `game.rs` holds only the
  functions learners write; `lib.rs` has the `Rules` table with one entry
  per function, and `SOLUTION`, which fills it with the finished ones;
  `app.rs` draws the game and handles input, calling every rule through the
  table; `steps.rs` has the goal, hint and checks of each step.
- `learn/<game>/`: the exercises. `src/stepNN_*.rs` are the files learners
  edit; `lib.rs` fills a `Rules` table with them, and `main.rs` starts
  learning mode with it.
- `kit/`: colors, drawing helpers, the list of games, the checks, the guide,
  and learning mode, which checks the learner's code in a second process (so
  a function that never stops can't take the window with it), and rebuilds
  and restarts when a file is saved. `kit/src/lessons/list.rs` holds the
  lessons, and `kit/src/quiz.rs` the window that shows them.
- `play/`: the program with every game in it.
- `tools/shots/`: draws any screen to a PNG without opening a window.

To add a game, see [ADDING_A_GAME.md](ADDING_A_GAME.md).
