# Adding a game

The Python games follow the web version: same steps, in the same order, with
the same checks, so a learner can switch languages. Read
[../web/ADDING_A_GAME.md](../web/ADDING_A_GAME.md) first for how steps are
designed. SameGame is the reference here: when in doubt, do what it does.

## Files

`games/<id>/`, the finished game:

| File | What goes in it |
| --- | --- |
| `__init__.py` | `META = GameMeta(title, blurb, order, draw_icon)`. This is all it takes to appear in the list. `draw_icon` draws a small picture into a square. |
| `model.py` | Data types (frozen dataclasses, NamedTuples) and constants. No logic. |
| `game.py` | **Only** the functions learners write, in step order, each with a docstring. Every function in it is one step. These are also the solutions. |
| `state.py` or similar | Code that puts the step functions together. Every function here takes `rules` and calls step functions as `rules.name(...)`. |
| `app.py` | `class App(GameApp)`: `handle_event`, `update(seconds)`, `draw(surface, rect)`. It also calls step functions only through `self.rules`. |
| `drawing.py` or similar | Helpers for checks and tests, such as turning a board into text. |

`learn/<id>/`, the exercises:

| File | What goes in it |
| --- | --- |
| `stepNN_<function_name>.py` | One per function in `game.py`, numbered from 01. A docstring explaining the task, then the function with a **starter** body under a `# TODO:` line. Earlier steps are imported with absolute imports: `from learn.<id>.step02_tile_at import tile_at`. |
| `__init__.py` | Imports every step's function, so the package has the same functions as `game.py`. |
| `steps.py` | `STEPS = [Step(name, file, goal, hint, try_it, checks), ...]`, in order. |
| `README.md` | A table of the steps: function, what the game does once it works, what it practices. |

`tests/test_steps.py` runs every check against `game.py` and checks that each
function there has exactly one step, file and export. Put other tests for the
game in `tests/test_<id>.py`.

## How learning mode works

`python learn.py <id>` gives the game's `App` the package `learn/<id>` as
`rules` instead of `games/<id>/game.py`. When any file in `learn/<id>/` is
saved, the runner reloads the step modules in number order, reruns the
checks, and makes a new `App`. An exception from the game shows the crash
screen with the learner's file and line, until the next save.

So: never import `game.py` in `app.py` or `state.py`. Starters must not raise
or hang, and the game must run with every combination of finished and
starter steps that comes before a given step.

After each save the guide says what changed (`games/shared/feedback.py`
compares the results before and after it): steps that pass now, a step that
stopped passing, more or fewer checks passing, or the same results. A step
that passes gets a message over the game and a card in the guide with its
`try_it`, so write `try_it` as something to do in the game right now.

## Quizzes on the basics

Learning mode has short, optional lessons on the parts of Python the steps
use, such as list comprehensions, `range`, loops, `in` and slices, each with
a box to try code in and a quiz (`games/shared/lessons.py`). The guide offers
each step the lessons that fit it: `games/shared/uses.py` reads the finished
function in `games/<id>/game.py` (with `ast`), lists what it uses (a
comprehension, `len()`, `.append()`, `//`, a function that calls itself...)
and matches that against each lesson's `code` and `params`. It also matches
each lesson's `hint` pattern against the step's hint, for code the hint
mentions. So a new game gets its lessons by itself. But:

- When a step needs a Python feature that no lesson covers, add a lesson
  instead of explaining the feature at length in the hint. A `Lesson` has a
  short explanation (code in backticks), an example for the playground, 3 to 6
  questions, and the patterns that find it. Put each question's right choice
  first; the quiz mixes them up, the same way every time.
- A `CodeQuestion` asks what its code gives: make its last line the value
  to guess. A `PickQuestion` asks which piece of code gives a value.
- `tests/test_lessons.py` runs the code of every question as the playground
  does, in a new Python, and checks that the right choice is exactly what it
  gives (written as `repr` writes values, or `'an error'` for a crash) and
  that no other choice is. It also checks that every lesson is offered by at
  least one step, and that most steps get some lesson.
- Finished lessons are saved with `games/shared/storage.py`, under the key
  `lessons.done`.

## Conventions

- Names are the web version's in snake_case: `tileAt` becomes `tile_at`.
- Check expectations use Python's spelling: `None`, `True`, `Cell(col=1, row=2)`.
  `check(call, run, expected, describe=repr, context=None)`.
- Randomness and time come in as parameters (`random=random.random`, `seconds`).
- Colors and fonts from `games/shared/theme.py` and `games/shared/ui.py`; use
  `ui.header`, `ui.Button`, `ui.layout_row`, `ui.board_frame` and
  `ui.result_panel` so every game looks alike. Pieces differ by shape too.
- Best scores with `games/shared/storage.py`, under the key `<id>.best`.
- Keyboard play where it makes sense; mouse for the rest.

## Shared helpers

Before writing a helper of your own, look in `games/shared/`. Besides the
ones above there are:

- `ui.result_panel(..., unit=, notes=, buttons=, picture=, primary=)`: a small
  unit after the score ("of 71"), small notes under it, a row of buttons (make
  the first one primary, or give `primary=` the index of the filled one), or a
  `ui.Picture(width, height, draw)` in place of the score. It returns the
  panel's rect.
- `ui.Stat(label, value, suffix=, icon=, active=)` in `ui.header`'s list, for
  a small suffix ("/10"), an icon in front of the label, or a line under it
  (whose turn it is). Plain `(label, value)` pairs still work.
- `ui.choice_row(surface, label, choices, x, y, selected=, enabled=, align=)`
  with `ui.Choice` buttons: a labelled row to pick one of, faded but still
  showing the pick while disabled (`Button.draw_faded`). `enabled` can also
  be a list, one for each button, to disable some options only.
- `ui.Button(..., min_width=)` for a button whose label changes, and
  `ui.KeyButton(label, key, action)` for one with its key after the label,
  as in Hit [H] (`key="enter"` draws the return arrow).
- `ui.pill(surface, text, size, color, fill, left, middle)`: a count or a
  word on a rounded label (`ui.pill_width` says how wide it gets), and
  `ui.popped(surface, image, place, t)` to pop it in as t goes from 0 to 1.
- `ui.text(..., symbols=True)` (and `ui.text_size`) for text with card suits
  or a minus sign, which it takes from a font that has them.
- Dashed outlines: `ui.dashed_rect(surface, color, rect, radius, width, dash, gap)`,
  `ui.dashed_stadium` and `ui.dashed_circle(..., round_ends=)`; `ui.dashed_line`
  goes along points such as `ui.rounded_points`, `ui.stadium_points` and
  `ui.circle_points` give.
- Smooth edges: `ui.smooth(size, draw, scale, background)` has `draw(big, scale)`
  draw on a see-through `ui.canvas` scale times bigger, then `ui.scale_down`s it.
  Give the canvas the background the picture goes on, or its edges shift color;
  `solid=True` makes solid parts solid again where pictures overlap (scaling
  down leaves them at alpha 253).
- `ui.symbol` shapes: circle, diamond, square, triangle, plus, cross, star, ring.
  `ui.SHAPES` has one for each color in `theme.PIECES`; `theme.PIECES_SIX` and
  `ui.SHAPES_SIX` add a sixth, white (`theme.WHITE_PIECE`) with a star.
- `theme.mix(a, b, t)` for colors, and `theme.ease_out`,
  `theme.ease_out_cubic`, `theme.ease_out_back`, `theme.ease_in`,
  `theme.ease_in_out` and `theme.approach` for animations.
- `ui.rich_text(surface, string, size, color, pos, wrap)` (and `ui.rich_size`)
  for text with `code` in backticks, **bold** and [[links]] in it.
- `ui.mark(surface, kind, rect, color)` draws a check, cross, bang, again
  arrow or close cross, and `ui.round_mark` puts one on a colored circle.
  The fonts lack these signs, so draw them this way. `ui.shadow` puts a soft
  shadow under a card.

## Before you finish

```sh
python -m pytest
python play.py <id>          # play it to the end
python learn.py <id> --check
python check_starters.py     # every step file still holds a starter that fails a check
```

Then, in a copy of this folder, fill in the steps one at a time and watch
`python learn.py <id>` reload, move on, and do what each `try_it` says. The
window can be driven without a screen: set `SDL_VIDEODRIVER=dummy`, make a
`Runner` from `games/shared/runner.py`, feed it events with `runner.step(events, seconds)`,
and save frames with `pygame.image.save(runner.screen, path)`.
