//! The logic of Sea Battle as small functions, in the order in which the
//! exercises in learn/seabattle build them up. Each is the solution to one exercise.

use crate::model::{Cell, DIRECTIONS, Direction, FLEET, SIZE, Ship};

/// The squares a ship covers, from its start onwards.
pub fn ship_cells(ship: Ship) -> Vec<Cell> {
    let Ship { start, length, direction } = ship;
    let mut cells = Vec::new();
    for i in 0..length {
        cells.push(match direction {
            Direction::Across => Cell { col: start.col + i, row: start.row },
            Direction::Down => Cell { col: start.col, row: start.row + i },
        });
    }
    cells
}

/// Whether every one of the cells is on the grid.
pub fn fits_on_grid(cells: &[Cell]) -> bool {
    cells.iter().all(|cell| (0..SIZE).contains(&cell.col) && (0..SIZE).contains(&cell.row))
}

/// Whether any of the cells is on a ship of the fleet, or right next to one.
pub fn touches_fleet(cells: &[Cell], fleet: &[Ship]) -> bool {
    for ship in fleet {
        for taken in ship_cells(*ship) {
            for cell in cells {
                if (cell.col - taken.col).abs() <= 1 && (cell.row - taken.row).abs() <= 1 {
                    return true;
                }
            }
        }
    }
    false
}

/// A ship of every length in FLEET, in that order, each at a random place
/// where it fits on the grid and doesn't touch the ships before it.
/// random() gives a number from 0 up to, but not including, 1.
pub fn random_fleet(random: &mut dyn FnMut() -> f64) -> Vec<Ship> {
    let mut fleet = Vec::new();
    for length in FLEET {
        let mut options = Vec::new();
        for row in 0..SIZE {
            for col in 0..SIZE {
                for direction in DIRECTIONS {
                    let ship = Ship { start: Cell { col, row }, length, direction };
                    let cells = ship_cells(ship);
                    if fits_on_grid(&cells) && !touches_fleet(&cells, &fleet) {
                        options.push(ship);
                    }
                }
            }
        }
        fleet.push(options[(random() * options.len() as f64) as usize]);
    }
    fleet
}

/// Whether the list has a cell with the same column and row as cell.
pub fn has_cell(cells: &[Cell], cell: Cell) -> bool {
    cells.contains(&cell)
}

/// The ship of the fleet that covers cell, or None if none does.
pub fn ship_at(fleet: &[Ship], cell: Cell) -> Option<Ship> {
    fleet.iter().find(|ship| has_cell(&ship_cells(**ship), cell)).copied()
}

/// Whether every square of the ship has been fired at.
pub fn is_sunk(ship: Ship, shots: &[Cell]) -> bool {
    ship_cells(ship).iter().all(|cell| has_cell(shots, *cell))
}

/// How many ships of the fleet are still afloat.
pub fn ships_left(fleet: &[Ship], shots: &[Cell]) -> usize {
    fleet.iter().filter(|ship| !is_sunk(**ship, shots)).count()
}

/// Whether every ship of the fleet is sunk.
pub fn fleet_sunk(fleet: &[Ship], shots: &[Cell]) -> bool {
    fleet.iter().all(|ship| is_sunk(*ship, shots))
}

/// A random square that hasn't been fired at yet, or None if there is none
/// left. random is from 0 up to, but not including, 1.
pub fn computer_shot(shots: &[Cell], random: f64) -> Option<Cell> {
    let mut free = Vec::new();
    for row in 0..SIZE {
        for col in 0..SIZE {
            if !has_cell(shots, Cell { col, row }) {
                free.push(Cell { col, row });
            }
        }
    }
    free.get((random * free.len() as f64) as usize).copied()
}

/// The squares left, right, above and below cell that are on the grid.
pub fn cells_around(cell: Cell) -> Vec<Cell> {
    let Cell { col, row } = cell;
    let around = [Cell { col: col - 1, row }, Cell { col: col + 1, row }, Cell { col, row: row - 1 }, Cell { col, row: row + 1 }];
    around.into_iter().filter(|each| fits_on_grid(&[*each])).collect()
}
