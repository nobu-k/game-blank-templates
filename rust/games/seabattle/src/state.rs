//! Puts the step functions together into a game that can be played.
//! Every function here that needs a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Cell, Direction, FLEET, GameState, Level, Phase, SIZE, Ship, ShotResult, Side, Tally};

/// Every square of the grid, row by row.
pub fn all_cells() -> Vec<Cell> {
    (0..SIZE * SIZE).map(|index| Cell { col: index % SIZE, row: index / SIZE }).collect()
}

pub fn is_on_grid(cell: Cell) -> bool {
    (0..SIZE).contains(&cell.col) && (0..SIZE).contains(&cell.row)
}

/// The cells that are on the grid. Learners' code may make others.
pub fn on_grid(cells: &[Cell]) -> Vec<Cell> {
    cells.iter().copied().filter(|cell| is_on_grid(*cell)).collect()
}

/// Why a ship can't go where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    OffTheGrid,
    Touching,
}

pub fn start_game(rules: &Rules, level: Level, tally: Tally, random: &mut dyn FnMut() -> f64) -> GameState {
    GameState {
        level,
        tally,
        phase: Phase::Placing,
        direction: Direction::Across,
        player_fleet: Vec::new(),
        computer_fleet: (rules.random_fleet)(random),
        player_shots: Vec::new(),
        computer_shots: Vec::new(),
    }
}

/// The next ship to place, starting at cell, or None if none is left.
pub fn next_ship(state: &GameState, cell: Cell) -> Option<Ship> {
    let length = *FLEET.get(state.player_fleet.len())?;
    (state.phase == Phase::Placing).then_some(Ship { start: cell, length, direction: state.direction })
}

/// Why a ship can't go where it is, or None if it can.
pub fn placement_problem(rules: &Rules, ship: Ship, fleet: &[Ship]) -> Option<Problem> {
    let cells = (rules.ship_cells)(ship);
    if !(rules.fits_on_grid)(&cells) {
        Some(Problem::OffTheGrid)
    } else if (rules.touches_fleet)(&cells, fleet) {
        Some(Problem::Touching)
    } else {
        None
    }
}

pub fn is_fleet_complete(fleet: &[Ship]) -> bool {
    fleet.len() >= FLEET.len()
}

/// What a shot at cell found, once shots (which include it) were fired.
pub fn shot_result(rules: &Rules, fleet: &[Ship], shots: &[Cell], cell: Cell) -> ShotResult {
    match (rules.ship_at)(fleet, cell) {
        None => ShotResult::Miss,
        Some(ship) if (rules.is_sunk)(ship, shots) => ShotResult::Sunk,
        Some(_) => ShotResult::Hit,
    }
}

/// Who sank the other's whole fleet, if anyone has yet.
pub fn winner_of(rules: &Rules, state: &GameState) -> Option<Side> {
    if state.phase != Phase::Battle {
        None
    } else if (rules.fleet_sunk)(&state.computer_fleet, &state.player_shots) {
        Some(Side::Player)
    } else if (rules.fleet_sunk)(&state.player_fleet, &state.computer_shots) {
        Some(Side::Computer)
    } else {
        None
    }
}

/// You fire first, then the two of you take turns.
pub fn whose_turn(rules: &Rules, state: &GameState) -> Option<Side> {
    if state.phase != Phase::Battle || winner_of(rules, state).is_some() {
        return None;
    }
    Some(if state.player_shots.len() <= state.computer_shots.len() { Side::Player } else { Side::Computer })
}

/// The tally with this game's result added, once it has a winner.
fn add_result(rules: &Rules, mut state: GameState) -> GameState {
    let level = state.level as usize;
    match winner_of(rules, &state) {
        Some(Side::Player) => state.tally[level].wins += 1,
        Some(Side::Computer) => state.tally[level].losses += 1,
        None => {}
    }
    state
}

// What you and the computer can do. Each gives the state unchanged when the
// move isn't allowed.

pub fn place(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    let mut next = state.clone();
    if let Some(ship) = next_ship(state, cell)
        && placement_problem(rules, ship, &state.player_fleet).is_none()
    {
        next.player_fleet.push(ship);
    }
    next
}

pub fn turn(state: &GameState) -> GameState {
    let mut next = state.clone();
    if state.phase == Phase::Placing {
        next.direction = if state.direction == Direction::Across { Direction::Down } else { Direction::Across };
    }
    next
}

pub fn undo(state: &GameState) -> GameState {
    let mut next = state.clone();
    if state.phase == Phase::Placing {
        next.player_fleet.pop();
    }
    next
}

pub fn random_placement(rules: &Rules, state: &GameState, random: &mut dyn FnMut() -> f64) -> GameState {
    let mut next = state.clone();
    if state.phase == Phase::Placing {
        next.player_fleet = (rules.random_fleet)(random);
    }
    next
}

pub fn start_battle(state: &GameState) -> GameState {
    let mut next = state.clone();
    if state.phase == Phase::Placing && is_fleet_complete(&state.player_fleet) {
        next.phase = Phase::Battle;
    }
    next
}

/// You fire at cell on the computer's grid.
pub fn fire(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if whose_turn(rules, state) != Some(Side::Player) || !is_on_grid(cell) || (rules.has_cell)(&state.player_shots, cell) {
        return state.clone();
    }
    let mut next = state.clone();
    next.player_shots.push(cell);
    add_result(rules, next)
}

/// The computer fires at cell on your grid.
pub fn computer_fire(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if whose_turn(rules, state) != Some(Side::Computer) || !is_on_grid(cell) {
        return state.clone();
    }
    let mut next = state.clone();
    next.computer_shots.push(cell);
    add_result(rules, next)
}

pub fn new_game(rules: &Rules, state: &GameState, random: &mut dyn FnMut() -> f64) -> GameState {
    start_game(rules, state.level, state.tally, random)
}

pub fn choose_level(rules: &Rules, state: &GameState, level: Level) -> GameState {
    let mut next = state.clone();
    if whose_turn(rules, state).is_none() {
        next.level = level;
    }
    next
}

/// The square on the other side of middle from cell.
fn beyond(cell: Cell, middle: Cell) -> Cell {
    Cell { col: 2 * middle.col - cell.col, row: 2 * middle.row - cell.row }
}

/// Where the computer fires next at fleet, your fleet, after shots. It only
/// uses what you'd tell it across the table: miss, hit or sunk.
///
/// - Easy: any square it hasn't fired at.
/// - Hard: next to a hit on a ship that isn't sunk yet, in line with two hits
///   if it has them. Otherwise only every other square, like the black squares
///   of a chessboard: even the shortest ship covers one of those.
///
/// None if it finds no square.
pub fn computer_target(rules: &Rules, fleet: &[Ship], shots: &[Cell], level: Level, random: &mut dyn FnMut() -> f64) -> Option<Cell> {
    if level == Level::Easy {
        return (rules.computer_shot)(shots, random());
    }
    let sunk: Vec<Ship> = fleet.iter().copied().filter(|ship| (rules.is_sunk)(*ship, shots)).collect();
    let open_hits: Vec<Cell> = shots
        .iter()
        .copied()
        .filter(|cell| (rules.ship_at)(fleet, *cell).is_some_and(|ship| !(rules.is_sunk)(ship, shots)))
        .collect();
    // Ships never touch, so nothing can be next to a sunk ship.
    let is_open = |cell: Cell| is_on_grid(cell) && !(rules.has_cell)(shots, cell) && !(rules.touches_fleet)(&[cell], &sunk);

    let targets: Vec<(Cell, Cell)> =
        open_hits.iter().flat_map(|&hit| (rules.cells_around)(hit).into_iter().filter(|&cell| is_open(cell)).map(move |cell| (cell, hit))).collect();
    // Two hits side by side are on the same ship, and ships are straight.
    let in_line: Vec<(Cell, Cell)> = targets.iter().copied().filter(|&(cell, hit)| (rules.has_cell)(&open_hits, beyond(cell, hit))).collect();
    let mut pick = |options: &[(Cell, Cell)]| options[((random() * options.len() as f64) as usize).min(options.len() - 1)].0;
    if !in_line.is_empty() {
        return Some(pick(&in_line));
    }
    if !targets.is_empty() {
        return Some(pick(&targets));
    }

    let ruled_out: Vec<Cell> = all_cells().into_iter().filter(|&cell| !is_open(cell)).collect();
    let odd_squares = all_cells().into_iter().filter(|cell| (cell.col + cell.row) % 2 == 1);
    let both: Vec<Cell> = ruled_out.iter().copied().chain(odd_squares).collect();
    (rules.computer_shot)(&both, random())
        .or_else(|| (rules.computer_shot)(&ruled_out, random()))
        .or_else(|| (rules.computer_shot)(shots, random()))
}
