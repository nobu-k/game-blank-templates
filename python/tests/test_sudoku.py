from dataclasses import replace

import pytest

from games.shared import storage
from games.sudoku import game
from games.sudoku import state as play
from games.sudoku.app import describe, load_best
from games.sudoku.grids import draw, grid_from
from games.sudoku.model import FILLED, GIVEN, HINT, LEVELS, STUCK, WRONG, Notice, Position
from games.sudoku.puzzles import PUZZLES

# Cell 0 is empty and 2, 3, 6 or 8 fit there, cell 1 is a given 4, and only
# a 6 fits in cell 2.
GIVENS = grid_from("""
    . 4 . | 7 . 9 | 1 5 .
    . . . | . 8 . | 7 4 .
    . . . | 5 . 4 | 2 . .
    . . . | . 7 2 | 4 . .
    5 8 1 | . 4 . | 9 2 7
    . . 4 | 9 5 . | . . .
    . . 2 | 6 . 3 | . . .
    . 7 8 | . 9 . | . . .
    . 9 3 | 8 . 7 | . 6 .
""")
SOLUTION = grid_from("""
    2 4 6 | 7 3 9 | 1 5 8
    9 3 5 | 2 8 1 | 7 4 6
    8 1 7 | 5 6 4 | 2 9 3
    3 6 9 | 1 7 2 | 4 8 5
    5 8 1 | 3 4 6 | 9 2 7
    7 2 4 | 9 5 8 | 6 3 1
    4 5 2 | 6 1 3 | 8 7 9
    6 7 8 | 4 9 5 | 3 1 2
    1 9 3 | 8 2 7 | 5 6 4
""")
START = replace(play.start_game("easy", 0, {}, 0.0), givens=GIVENS, grid=GIVENS, solution=SOLUTION)
EMPTIES = [cell for cell, digit in enumerate(GIVENS) if digit == 0]


def at(cell: int) -> Position:
    return Position(cell // 9, cell % 9)


def select(state, cell):
    return play.select(state, at(cell))


def enter(state, digit, now=1.0):
    return play.enter(game, state, digit, now)


def solve_all(state, now):
    """Writes the solution into every empty cell, the last one at now."""
    for cell in EMPTIES:
        state = enter(select(state, cell), SOLUTION[cell], now)
    return state


# Every puzzle has exactly one solution.


def count_solutions(start, limit=2):
    """How many solutions the grid has, counting no further than limit. Fills
    the cell with the fewest digits that fit first, so it's quick."""
    grid = list(start)
    peers = [game.peers(cell) for cell in range(81)]
    found = 0

    def fits(cell):
        return set(range(1, 10)) - {grid[peer] for peer in peers[cell]}

    def search():
        nonlocal found
        best, best_digits = None, None
        for cell in range(81):
            if grid[cell] == 0:
                digits = fits(cell)
                if best_digits is None or len(digits) < len(best_digits):
                    best, best_digits = cell, digits
                    if len(digits) <= 1:
                        break
        if best is None:
            found += 1
            return
        for digit in sorted(best_digits):
            if found >= limit:
                return
            grid[best] = digit
            search()
            grid[best] = 0

    if all(digit == 0 or digit in fits(cell) for cell, digit in enumerate(grid)):
        search()
    return found


def all_puzzles():
    for level in LEVELS:
        for number, (givens, solution) in enumerate(PUZZLES[level]):
            yield pytest.param(grid_from(givens), grid_from(solution), id=f"{level}-{number}")


@pytest.mark.parametrize("level", LEVELS)
def test_every_level_has_several_different_puzzles(level):
    assert len(PUZZLES[level]) >= 5
    assert len({givens for givens, _ in PUZZLES[level]}) == len(PUZZLES[level])


@pytest.mark.parametrize(("givens", "solution"), list(all_puzzles()))
def test_every_puzzle_has_exactly_one_solution_and_the_solver_finds_it(givens, solution):
    assert len(givens) == 81 and len(solution) == 81
    assert game.is_solved(solution)
    assert all(digit == 0 or digit == solution[cell] for cell, digit in enumerate(givens))
    assert count_solutions(givens) == 1
    assert game.solve(givens) == solution


def test_the_counter_tells_one_solution_from_none_and_from_more():
    assert count_solutions(SOLUTION) == 1
    assert count_solutions(GIVENS) == 1
    # Two pairs of cells could each take a 4 and a 6 either way round.
    assert count_solutions([0 if cell in (22, 23, 40, 41) else digit for cell, digit in enumerate(SOLUTION)]) == 2
    assert count_solutions([0] * 81) == 2
    assert count_solutions([5, 5] + [0] * 79) == 0


def test_hint_finishes_every_easy_puzzle_on_its_own():
    for givens, solution in PUZZLES["easy"]:
        grid = grid_from(givens)
        single = game.single_candidate(grid)
        while single is not None:
            grid = game.set_value(grid, single.cell, single.digit)
            single = game.single_candidate(grid)
        assert grid == grid_from(solution)


# Grids as text


def test_grid_from_reads_what_draw_draws():
    assert grid_from(draw(GIVENS)) == GIVENS
    assert draw(GIVENS).splitlines()[0] == ". 4 . | 7 . 9 | 1 5 ."
    assert draw(GIVENS).splitlines()[3] == "------+-------+------"


# The game


def test_start_game_starts_the_puzzle_with_no_marks_and_nothing_selected():
    fresh = play.start_game("medium", 1, {}, 0.0)
    assert fresh.givens == grid_from(PUZZLES["medium"][1][0])
    assert fresh.solution == grid_from(PUZZLES["medium"][1][1])
    assert fresh.grid == fresh.givens
    assert len(fresh.marks) == 81 and all(marks == [] for marks in fresh.marks)
    assert fresh.selected is None


def test_writes_and_erases_digits_but_leaves_the_givens_alone():
    written = enter(select(START, 0), 2)
    assert written.grid[0] == 2
    assert enter(written, 0).grid[0] == 0
    given = enter(select(START, 1), 5)
    assert given.grid[1] == 4
    assert given.notice == Notice(GIVEN)


def test_does_nothing_with_a_digit_while_no_cell_is_selected():
    assert enter(START, 5) is START


def test_moves_the_selection_with_the_arrows_staying_on_the_grid():
    first = play.move(START, 1, 0)
    assert first.selected == Position(0, 0)
    moved = play.move(play.move(first, 1, 0), 0, -1)
    assert moved.selected == Position(1, 0)
    assert play.move(select(START, 80), 1, 1).selected == Position(8, 8)


def test_pencils_marks_in_and_out_but_only_in_empty_cells():
    marked = select(play.toggle_pencil(START), 0)
    for digit in (2, 3, 8, 2):
        marked = enter(marked, digit)
    assert marked.marks[0] == [3, 8]
    assert marked.grid[0] == 0
    assert enter(marked, 0).marks[0] == []

    filled = enter(play.toggle_pencil(enter(select(START, 0), 2)), 3)
    assert filled.marks[0] == []
    assert filled.notice == Notice(FILLED)


def test_rubs_out_the_same_pencil_mark_around_a_new_digit():
    # Cells 0 and 2 share row 0 with cell 4; cell 80 is far away.
    marked = play.toggle_pencil(START)
    for cell in (0, 2, 80):
        marked = enter(select(marked, cell), 3)
    after = enter(select(play.toggle_pencil(marked), 4), 3)
    assert after.marks[0] == []
    assert after.marks[2] == []
    assert after.marks[80] == [3]


def test_fills_in_the_candidates_of_every_empty_cell_as_marks():
    filled = play.fill_marks(game, START)
    assert filled.marks[0] == [2, 3, 6, 8]
    assert filled.marks[2] == [6]
    assert filled.marks[1] == []


def test_gives_a_hint_where_only_one_digit_fits():
    after = play.hint(game, START, 1.0)
    assert after.grid[2] == 6
    assert after.hints == 1
    assert after.selected == at(2)
    assert after.notice == Notice(HINT, cell=2, digit=6)
    assert describe(after, set()) == "Hint: only 6 fits in row 1, column 3."


def test_points_out_a_wrong_digit_before_it_gives_a_hint():
    wrong = enter(select(START, 80), 1)
    after = play.hint(game, wrong, 1.0)
    assert after.notice == Notice(WRONG, cell=80)
    assert after.selected == at(80)
    assert after.grid == wrong.grid
    assert describe(after, set()) == "The 1 in row 9, column 9 doesn’t belong there."


def test_says_so_when_no_cell_has_only_one_digit_left():
    # Two pairs of cells could each take a 4 and a 6 either way round.
    stuck = [0 if cell in (22, 23, 40, 41) else digit for cell, digit in enumerate(SOLUTION)]
    after = play.hint(game, replace(START, grid=stuck), 1.0)
    assert after.grid is stuck
    assert after.notice == Notice(STUCK)


def test_ends_a_solved_game_and_records_the_time_without_hints_as_the_best():
    done = solve_all(START, 65.0)
    assert done.ended_at == 65.0
    assert done.is_record
    assert done.best == {"easy": 65}
    assert enter(select(done, 0), 0).grid is done.grid
    assert play.hint(game, done, 70.0).grid is done.grid
    assert describe(done, set()) == "Solved! Every row, column and box holds 1 to 9."


def test_keeps_a_faster_best_time():
    done = solve_all(replace(START, best={"easy": 50}), 65.0)
    assert not done.is_record
    assert done.best == {"easy": 50}


def test_does_not_count_a_game_with_hints_for_the_best_time():
    done = solve_all(play.hint(game, START, 1.0), 65.0)
    assert done.ended_at == 65.0
    assert not done.is_record
    assert done.best == {}


def test_shows_the_solution_when_the_player_gives_up():
    after = play.give_up(game, enter(select(START, 0), 3), 5.0)
    assert after.shown == SOLUTION
    assert after.grid[0] == 3
    assert after.ended_at == 5.0
    assert after.best == {}
    assert enter(select(after, 2), 6).grid is after.grid
    assert describe(after, set()).startswith("Here’s the solution.")


def test_starts_a_new_game_and_keeps_the_best_times():
    best = {"hard": 300}
    after = play.new_game(replace(START, best=best), "hard", 2, 9.0)
    assert after.level == "hard"
    assert after.givens == grid_from(PUZZLES["hard"][2][0])
    assert after.started_at == 9.0
    assert after.best is best


def test_pick_puzzle_picks_any_puzzle_of_the_level_but_the_last_one():
    for value in (0, 0.3, 0.6, 0.999):
        number = play.pick_puzzle("medium", 3, lambda value=value: value)
        assert number != 3
        assert 0 <= number < len(PUZZLES["medium"])


def test_counts_whole_seconds_until_the_end_of_the_game():
    assert play.seconds_taken(START, 4.999) == 4
    assert play.seconds_taken(replace(START, ended_at=61.0), 99.0) == 61


def test_shows_minutes_and_seconds():
    assert play.format_time(0) == "0:00"
    assert play.format_time(65) == "1:05"
    assert play.format_time(600) == "10:00"


def test_the_line_under_the_grid_describes_the_selected_cell():
    assert describe(START, set()) == "Pick a cell, then a digit."
    assert describe(select(START, 0), set()) == "Row 1, column 1 is empty."
    assert describe(select(play.toggle_pencil(START), 0), set()) == "Row 1, column 1. Pencil is on: digits go in as marks."
    assert describe(select(START, 1), set()) == "Row 1, column 2: 4, from the puzzle."
    clash = enter(select(START, 0), 4)
    assert describe(clash, set(game.conflicts(clash.grid))) == "Row 1, column 1: 4, and it clashes with another 4."


def test_best_times_survive_only_when_they_make_sense(tmp_path, monkeypatch):
    monkeypatch.setattr(storage, "PATH", tmp_path / "scores.json")
    storage.save("sudoku.best", {"easy": 65, "medium": "fast", "hard": -3})
    assert load_best() == {"easy": 65}
