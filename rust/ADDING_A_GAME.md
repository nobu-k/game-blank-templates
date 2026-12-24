# Adding a game

The Rust games follow the web version: same steps, in the same order, with the
same checks, so a learner can switch languages. Read
[../web/ADDING_A_GAME.md](../web/ADDING_A_GAME.md) first for how steps are
designed. SameGame is the reference here: when in doubt, do what it does.

## Files

`games/<id>/`, a library crate named `<id>`, the finished game:

| File | What goes in it |
| --- | --- |
| `Cargo.toml` | Copy SameGame's: `kit` as a dependency, `egui_kittest` as a dev-dependency. |
| `src/model.rs` | Data types and constants. No logic. Derive `Clone, Debug, PartialEq` (and `Copy` for small ones): checks print values with `{:?}`. |
| `src/game.rs` | **Only** the functions learners write, in step order, each with a doc comment. These are the solutions. |
| `src/lib.rs` | `Rules`, a struct with one `fn` pointer per function in `game.rs`, in step order; `SOLUTION: Rules`; `META: kit::Meta` with an `icon` function; `entry()` and `learning(rules)`, as in SameGame. |
| `src/state.rs` or similar | Code that puts the step functions together. Every function takes `&Rules` and calls steps as `(rules.name)(...)`. |
| `src/app.rs` | `App::new(rules: Rules)` and `impl kit::Game for App`: one `ui(&mut self, ui)` that handles input and draws. It too calls steps only through `self.rules`. |
| `src/steps.rs` | `pub fn steps() -> Vec<kit::checks::Step<Rules>>`, in order. Each step's `checks` is a function from `Rules` to its checks. |
| `tests/steps.rs` | Runs every check on `SOLUTION`, and checks every step file exists. Copy SameGame's. |
| `tests/app.rs` | Plays the game through its window with `egui_kittest` and `kit::Window`. Call `kit::storage::use_memory()` first, so tests don't write to the home folder. |

`learn/<id>/`, a crate named `<id>-learn`, the exercises:

| File | What goes in it |
| --- | --- |
| `src/stepNN_<function_name>.rs` | One per function in `game.rs`, numbered from 01. A `//!` comment explaining the task (diagrams in \`\`\`text blocks, or rustdoc runs them as tests), then the function with a **starter** body under a `// TODO:` line. Earlier steps come in with `use crate::step02_tile_at::tile_at;`. |
| `src/lib.rs` | `#![allow(unused)]`, a `pub mod` per step, and `pub const RULES: <id>::Rules` filled with the learner's functions. |
| `src/main.rs` | `fn main() -> kit::Result { kit::learn::run(<id>::learning(<id>_learn::RULES)) }` |
| `README.md` | A table of the steps: function, what the game does once it works, what it practices. |

Then register the game in four places:

1. `Cargo.toml` (workspace): `<id> = { path = "games/<id>" }` and `<id>-learn = { path = "learn/<id>" }` under `[workspace.dependencies]`. The `members` globs already include the folders, so do this first: until these lines are in, the learn crate's `<id>.workspace = true` stops the whole workspace from loading.
2. `play/Cargo.toml` and `play/src/lib.rs`: the dependency, and `<id>::entry()` in `games()`.
3. `tools/shots/Cargo.toml` and `tools/shots/src/main.rs`: both crates, and a line in `learning()`.
4. The table in [README.md](README.md).

## How learning mode works

`cargo run -p <id>-learn` builds the learner's crate, which fills a `Rules`
table with the learner's functions and hands it to the game. Before the
window opens, the program runs the checks in a second copy of itself, so a
stack overflow or an endless loop shows up as a message, not a dead window.
A panic in the game shows the crash screen with the learner's file and line.
When a file in `learn/<id>/src` is saved, the program runs `cargo build` and,
if that works, starts again with the new build; if not, the guide shows the
compiler's errors and the old build keeps running.

Before it starts again, the program puts a short summary of the results in
the environment variable `KIT_RESULTS_BEFORE`: how many steps pass, how many
checks of the next step pass, and a hash of what the learner's function gave
in those checks. The new program
compares that with its own results (`kit::feedback::compare`) and tells the
learner what the save changed, in a toast over the game and at the top of the
guide: a step passed (a green card with confetti), closer, further, a step
stopped passing, or the same. The first start has no summary, so it says
nothing extra.

So: never call `game.rs` from `app.rs` or `state.rs`. Starters must compile,
must not panic, loop or recurse forever, and the game must run with every
combination of finished and starter steps that comes before a given step.
Indexing that a starter could get wrong (`board[x]` with x from the learner)
should go through checked code in the app, or the crash screen will show
on the first frame.

## Lessons and quizzes

The guide offers lessons under each step. It finds them by itself, in the
finished function in `games/<id>/src/game.rs`: from `pub fn <name>(` to the
next line that starts with `pub fn`, without comment lines. A helper
function (a plain `fn`) after it counts as part of it, so keep helpers below
the function that uses them. Each lesson has patterns to look for in the body,
in the signature and in the step's hint; in a pattern, `#` stands for a name
or a number, so `#[` finds `board[row]` and `for # in` finds any `for`
loop. A new game needs nothing more, unless its solutions use something
that no lesson covers. `play/tests/lessons.rs` checks that every lesson is
offered by some step and that fewer than one step in ten gets none.

To add a lesson, add a `Lesson` to `kit/src/lessons/list.rs`, in the group
it belongs to. Rust can't run code from a string, so every piece of code is
written twice, with the `code!` macro: the text to show, then the same code
as Rust, statements in braces and then the value to show:

```rust
code!("let v = vec![1, 2, 3];
&v[1..]" => {
    let v = vec![1, 2, 3];
} &v[1..])
```

A question's right answer comes first; the window mixes up the choices.
Answers are written as `{:?}` writes them (`"hi"` with its quotes,
`Some(3)`, `[1, 2]`), or `PANICS` for code that panics. `kit/tests/lessons.rs`
checks that the text and the code are the same (apart from spaces), that the
first choice is what the code gives and no other choice is, and that every
example runs. Give the lesson a short `label` for its button, the lessons to
read first in `before`, and the patterns that find it in `code`,
`signature` and `hint`. Keep the words plain: learners may be children.

## Conventions

- Names are the web version's in snake_case: `tileAt` becomes `tile_at`.
- Pass values the way Rust would: `&Board` for reading, `Board` when the
  function makes a changed one (the doc comment says it owns it and may change
  it). Randomness comes in as an `f64` from 0 up to 1, or as a closure;
  time comes in as seconds.
- Check expectations use Rust's `{:?}` spelling: `None`, `Some(Tile { id: 0, color: 1 })`, `Cell { col: 1, row: 2 }`, `true`.
  `kit::checks::check(call, run, expected)` for `{:?}`; `Check::new(call, run, expected, describe)` for anything else.
  `.with_context(label, text)` shows the board or whatever else the call is about.
- Subtracting from a `usize` below zero panics in Rust, where JavaScript and
  Python carry on. Give such steps checks at the edges (a corner cell, a store
  pit) so the panic shows up in that step's checks, not later in the game.
- Colors from `kit::theme`; text, buttons, the header, the board frame, the
  result panel and piece symbols from `kit::ui`, so every game looks alike.
  Pieces differ by shape too.
- Best scores with `kit::storage`, under keys starting with `<id>.`.
- Keyboard play where it makes sense; mouse for the rest.

## Shared helpers

Look in `kit::ui` and `kit::theme` before writing a drawing helper of your own:

- `ui::button`, and `ui::button_min_width` for a button whose label changes (Start, Pause).
- `ui::choice_row(ui, "Level", &names, selected, enabled)`: a label and its options, the
  selected one filled; disabled, the row fades but still shows the selection. It reads label
  first in a right-to-left layout too. `ui::choice` is one option.
- `ui::choice_row_each` is `choice_row` with one `enabled` per option, such as a bet you
  can't pay.
- `ui::key_button(ui, "Hit", "H", look, enabled)`: a button with its key beside the label,
  Hit [H]; the key `"enter"` draws the return arrow (`ui::enter_key`).
- `ui::header` takes `(label, value)` pairs; `ui::header_stats` takes `ui::Stat`s:
  `Stat::new(label, value)` with `.suffix("/10")`, `.icon(size, &draw)`, `.active(amount)`
  (the line under whose turn it is, 0 to 1) and `.min_width(width)`. `ui::header_numbers`
  draws the stats without the title.
- `ui::result_panel` has a title, lines, a score, a badge and one button.
  `ui::result_panel_with(ui, over, &ui::Panel { title, score, ..ui::Panel::default() })` has
  more: a `unit` after the score, `lines_below` it and smaller `notes`, several `buttons`
  (`primary` is the filled one), or room for a `drawing` in place of the score. It returns
  the panel's rect, the drawing's rect and the index of a clicked button.
- `ui::symbol` shapes: Circle, Diamond, Square, Triangle, Plus, Star, Cross and Ring.
  `theme::PIECES_SIX` and `ui::SHAPES_SIX` add a sixth piece color, white
  (`theme::WHITE_PIECE`), with a star.
- Dashed outlines: `ui::dashed_line(painter, &points, closed, stroke, dash, gap)`,
  `ui::dashed_rect` (rounded corners), `ui::dashed_stadium` and `ui::dashed_circle`
  (dashes spaced evenly all round, with round ends if you like). `ui::rounded_points`,
  `ui::stadium_points` and `ui::circle_points` give the outlines as points.
- `ui::pill(painter, text, size, color, fill, left, middle, padding)`: text in a rounded
  pill, as shapes, and its right edge. `ui::popped(painter, shapes, center, t)` pops shapes
  in as t goes from 0 to 1; `ui::tessellate` and `ui::reshape` turn shapes into a mesh you
  can move and fade.
- `theme::mix(a, b, t)` for colors; `theme::ease_out`, `ease_out_cubic`, `ease_in`,
  `ease_in_out` and `approach(value, target, step)` for animations.

## Before you finish

```sh
cargo test --workspace
cargo run -p <id>-learn -- --check
cargo run -p <id>-learn -- --check-starters     # every starter fails a check
cargo run -p shots -- play <id> out.png            # and look at it
cargo run -p shots -- learn <id> learn.png
cargo run -p shots -- solved <id> solved.png
```

`shots` draws a screen to a PNG without opening a window, after running
actions such as `hover:X,Y`, `click:X,Y`, `press:X,Y`/`release:X,Y` for a
drag, `key:ArrowLeft` and `key:Ctrl+Z` (see `tools/shots/src/main.rs`).
`label:Map` clicks the button called Map, `lesson:map` and `quizzes` open
the quiz window, and `scroll:X,Y,DY` turns the mouse wheel. Each learning-mode
run prints its results as `KIT_RESULTS_BEFORE=...`; set that variable (with
other numbers) to see the toast and notes for a save. Then, in a copy of this folder, fill in the steps
one at a time; after each, `cargo run -p <id>-learn -- --check` should count
one more step done, and `cargo run -p shots -- learn-real <id> step.png ...`
should show the game doing what that step's `try_it` says.
