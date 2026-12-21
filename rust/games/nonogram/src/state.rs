//! Puts the functions of game.rs together into a game that can be played.
//! Every function here that needs a step function takes the Rules.

use std::collections::BTreeMap;

use kit::Random;

use crate::Rules;
use crate::model::{
    Cell, Clues, GameState, Grid, Kind, MAX_SECONDS, Mark, PICTURE_COLORS, RANDOM_TRIES, Stroke, Tool,
};
use crate::pictures::{picture, pictures};
use crate::solver::solve_by_lines;

/// The grid made size × size: anything missing is empty, anything more left out.
/// So the game keeps going whatever a step function makes.
pub fn fit(grid: &Grid, size: usize) -> Grid {
    (0..size).map(|row| (0..size).map(|col| grid.get(row).and_then(|line| line.get(col)).copied().unwrap_or(Mark::Empty)).collect()).collect()
}

/// The numbers beside the rows and above the columns of a picture.
pub fn clues_for(rules: &Rules, picture: &Grid) -> Clues {
    let lines = 0..picture.len();
    Clues {
        rows: lines.clone().map(|row| (rules.runs_of)(&(rules.row_of)(picture, row))).collect(),
        columns: lines.map(|col| (rules.runs_of)(&(rules.column_of)(picture, col))).collect(),
    }
}

pub fn empty_grid(size: usize) -> Grid {
    vec![vec![Mark::Empty; size]; size]
}

/// The grid with mark on each of cells that holds was.
pub fn paint(grid: &Grid, cells: &[Cell], was: Mark, mark: Mark) -> Grid {
    let mut painted = grid.clone();
    for cell in cells {
        let (Ok(row), Ok(col)) = (usize::try_from(cell.row), usize::try_from(cell.col)) else { continue };
        if let Some(each) = painted.get_mut(row).and_then(|line| line.get_mut(col))
            && *each == was
        {
            *each = mark;
        }
    }
    painted
}

/// What a tool makes of a mark. Crossing out a cross takes it away.
pub fn mark_for(rules: &Rules, tool: Tool, mark: Mark) -> Mark {
    match tool {
        Tool::Fill => (rules.next_mark)(mark),
        Tool::Cross if mark == Mark::Crossed => Mark::Empty,
        Tool::Cross => Mark::Crossed,
    }
}

/// Whole seconds from start to end, as the clock shows them.
pub fn seconds_between(start: Option<f64>, end: f64) -> u32 {
    let Some(start) = start else { return 0 };
    (end - start).floor().clamp(0.0, f64::from(MAX_SECONDS)) as u32
}

/// Whole seconds as minutes and seconds, such as 1:05.
pub fn format_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// A random picture of the size, other than the one played last.
pub fn pick_picture(size: usize, last: Option<usize>, random: &mut dyn FnMut() -> f64) -> usize {
    let choices: Vec<usize> = (0..pictures(size).len()).filter(|number| Some(*number) != last).collect();
    choices[((random() * choices.len() as f64) as usize).min(choices.len() - 1)]
}

/// A random picture whose clues lead to it without guessing. After
/// RANDOM_TRIES pictures that all need guessing, the last one will do: any
/// grid that fits the clues counts as solved.
pub fn random_puzzle(rules: &Rules, size: usize, random: &mut dyn FnMut() -> f64) -> Grid {
    let mut picture = fit(&(rules.random_picture)(size, random), size);
    for _ in 1..RANDOM_TRIES {
        if solve_by_lines(&clues_for(rules, &picture), size).is_some() {
            break;
        }
        picture = fit(&(rules.random_picture)(size, random), size);
    }
    picture
}

/// A new puzzle of the given size and kind, picked with the seed's random
/// numbers. last is the picture to skip, so New game never repeats it.
pub fn start_game(rules: &Rules, size: usize, kind: Kind, seed: u64, best: BTreeMap<usize, u32>, last: Option<usize>) -> GameState {
    let mut generator = Random::seeded(seed);
    let mut random = move || generator.next_f64();
    let fresh = GameState {
        size,
        kind,
        number: None,
        name: None,
        color: PICTURE_COLORS[0],
        clues: Clues::default(),
        grid: empty_grid(size),
        past: Vec::new(),
        stroke: None,
        started_at: None,
        ended_at: None,
        best,
        is_record: false,
    };
    match kind {
        Kind::Picture => {
            let number = pick_picture(size, last, &mut random);
            let picture = picture(size, number);
            GameState { number: Some(number), name: Some(picture.name), color: picture.color, clues: clues_for(rules, &picture.grid), ..fresh }
        }
        Kind::Random => {
            let picture = random_puzzle(rules, size, &mut random);
            let color = PICTURE_COLORS[((random() * PICTURE_COLORS.len() as f64) as usize).min(PICTURE_COLORS.len() - 1)];
            GameState { color, clues: clues_for(rules, &picture), ..fresh }
        }
    }
}

pub fn is_over(state: &GameState) -> bool {
    state.ended_at.is_some()
}

/// The state with its stroke done, ready for Undo if it changed anything.
fn end_stroke(state: &GameState) -> GameState {
    let mut ended = state.clone();
    if let Some(stroke) = ended.stroke.take()
        && stroke.before != ended.grid
    {
        ended.past.push(stroke.before);
    }
    ended
}

/// A button goes down on a square: a stroke begins.
pub fn press(rules: &Rules, state: &GameState, cell: Cell, tool: Tool, now: f64) -> GameState {
    if is_over(state) {
        return state.clone();
    }
    let ended = end_stroke(state);
    let before = ended.grid.clone();
    let was = (rules.cell_at)(&before, cell);
    let mark = mark_for(rules, tool, was);
    GameState {
        grid: paint(&before, &(rules.paint_line)(cell, cell), was, mark),
        stroke: Some(Stroke { from: cell, to: cell, was, mark, before }),
        started_at: state.started_at.or(Some(now)),
        ..ended
    }
}

/// The stroke reaches another square.
pub fn drag(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    let Some(stroke) = &state.stroke else { return state.clone() };
    if is_over(state) || stroke.to == cell {
        return state.clone();
    }
    GameState {
        grid: paint(&stroke.before, &(rules.paint_line)(stroke.from, cell), stroke.was, stroke.mark),
        stroke: Some(Stroke { to: cell, ..stroke.clone() }),
        ..state.clone()
    }
}

/// The button comes up: the stroke is done, and it may have solved the puzzle.
pub fn release(rules: &Rules, state: &GameState, now: f64) -> GameState {
    if is_over(state) || state.stroke.is_none() {
        return state.clone();
    }
    let following = end_stroke(state);
    if following.past.len() == state.past.len() || !(rules.is_solved)(&following.grid, &following.clues) {
        return following;
    }
    let seconds = seconds_between(following.started_at, now);
    let is_record = state.best.get(&state.size).is_none_or(|previous| seconds < *previous);
    let mut best = state.best.clone();
    if is_record {
        best.insert(state.size, seconds);
    }
    GameState { ended_at: Some(now), is_record, best, ..following }
}

pub fn undo(state: &GameState) -> GameState {
    let mut undone = state.clone();
    if is_over(state) || state.stroke.is_some() {
        return undone;
    }
    if let Some(previous) = undone.past.pop() {
        undone.grid = previous;
    }
    undone
}

pub fn clear(state: &GameState) -> GameState {
    let grid = empty_grid(state.size);
    if is_over(state) || state.stroke.is_some() || state.grid == grid {
        return state.clone();
    }
    let mut cleared = state.clone();
    cleared.past.push(std::mem::replace(&mut cleared.grid, grid));
    cleared
}

pub fn new_game(rules: &Rules, state: &GameState, size: usize, kind: Kind, seed: u64) -> GameState {
    let is_same = size == state.size && kind == state.kind;
    start_game(rules, size, kind, seed, state.best.clone(), if is_same { state.number } else { None })
}
