//! Every puzzle has exactly one solution, and the finished functions find it.

use sudoku::game;
use sudoku::grids::grid_from;
use sudoku::model::{Grid, LEVELS, Level};
use sudoku::puzzles::puzzles;

/// How many solutions the grid has, counting no further than limit. Fills the
/// cell with the fewest digits that fit first, so it's quick.
fn count_solutions(start: &Grid, limit: usize) -> usize {
    let peers: Vec<Vec<usize>> = (0..81).map(game::peers).collect();
    let fits = |grid: &Grid, cell: usize| -> Vec<u8> { (1..=9).filter(|digit| peers[cell].iter().all(|&peer| grid[peer] != *digit)).collect() };

    fn search(grid: &mut Grid, found: &mut usize, limit: usize, fits: &dyn Fn(&Grid, usize) -> Vec<u8>) {
        let mut best: Option<(usize, Vec<u8>)> = None;
        for cell in 0..81 {
            if grid[cell] == 0 {
                let digits = fits(grid, cell);
                if best.as_ref().is_none_or(|(_, known)| digits.len() < known.len()) {
                    let done = digits.len() <= 1;
                    best = Some((cell, digits));
                    if done {
                        break;
                    }
                }
            }
        }
        let Some((cell, digits)) = best else {
            *found += 1;
            return;
        };
        for digit in digits {
            if *found >= limit {
                return;
            }
            grid[cell] = digit;
            search(grid, found, limit, fits);
            grid[cell] = 0;
        }
    }

    let mut grid = *start;
    if !(0..81).all(|cell| grid[cell] == 0 || fits(&grid, cell).contains(&grid[cell])) {
        return 0;
    }
    let mut found = 0;
    search(&mut grid, &mut found, limit, &fits);
    found
}

fn solution() -> Grid {
    grid_from(
        "246739158 935281746 817564293 369172485 581346927 724958631 452613879 678495312 193827564",
    )
}

#[test]
fn every_level_has_several_different_puzzles() {
    for level in LEVELS {
        let all = puzzles(level);
        assert!(all.len() >= 5, "{level:?}");
        for (index, (givens, _)) in all.iter().enumerate() {
            assert!(all[..index].iter().all(|(other, _)| other != givens), "{level:?} has a puzzle twice");
        }
    }
}

#[test]
fn every_puzzle_has_exactly_one_solution_and_the_solver_finds_it() {
    for level in LEVELS {
        for (number, (givens, answer)) in puzzles(level).iter().enumerate() {
            let name = format!("{} puzzle {number}", level.id());
            assert_eq!(givens.len(), 81, "{name}");
            assert_eq!(answer.len(), 81, "{name}");
            let (givens, answer) = (grid_from(givens), grid_from(answer));
            assert!(game::is_solved(&answer), "{name}: its solution isn't solved");
            assert!((0..81).all(|cell| givens[cell] == 0 || givens[cell] == answer[cell]), "{name}: givens differ from the solution");
            assert_eq!(count_solutions(&givens, 2), 1, "{name}");
            assert_eq!(game::solve(&givens), Some(answer), "{name}");
        }
    }
}

#[test]
fn the_counter_tells_one_solution_from_none_and_from_more() {
    assert_eq!(count_solutions(&solution(), 2), 1);
    assert_eq!(count_solutions(&grid_from(puzzles(Level::Easy)[0].0), 2), 1);
    // Two pairs of cells could each take a 4 and a 6 either way round.
    let mut stuck = solution();
    for cell in [22, 23, 40, 41] {
        stuck[cell] = 0;
    }
    assert_eq!(count_solutions(&stuck, 2), 2);
    assert_eq!(count_solutions(&[0; 81], 2), 2);
    let mut clash = [0; 81];
    clash[0] = 5;
    clash[1] = 5;
    assert_eq!(count_solutions(&clash, 2), 0);
}

#[test]
fn hint_finishes_every_easy_puzzle_on_its_own() {
    for (givens, answer) in puzzles(Level::Easy) {
        let mut grid = grid_from(givens);
        while let Some(single) = game::single_candidate(&grid) {
            grid = game::set_value(grid, single.cell, single.digit);
        }
        assert_eq!(grid, grid_from(answer));
    }
}
