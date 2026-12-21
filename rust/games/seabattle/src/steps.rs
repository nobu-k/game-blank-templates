//! The steps of Sea Battle, in order, with the checks that tell when each one works.

use std::collections::HashSet;

use kit::Random;
use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{KEY, cells_of, draw_grid, draw_sea, fleet_problems, ship};
use crate::model::{Cell, Direction, SIZE, Ship};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// Random numbers from 0 up to 1, the same ones for the same seed.
fn random_from(seed: u64) -> impl FnMut() -> f64 {
    let mut random = Random::seeded(seed);
    move || random.next_f64()
}

/// The context for a check about a fleet and the shots at it.
fn on_sea(check: Check, fleet: &[Ship], shots: &[Cell]) -> Check {
    check.with_context("grid (row 0 is the top row)", draw_sea(fleet, shots, &[])).with_context("key", KEY)
}

/// One cell per line, sorted, because their order doesn't matter.
#[allow(clippy::ptr_arg)] // Check::new hands the describer a &Vec, so it can't take a slice.
fn describe_cells(cells: &Vec<Cell>) -> String {
    let mut cells = cells.clone();
    cells.sort_by_key(|cell| (cell.row, cell.col));
    if cells.is_empty() { "an empty Vec".to_owned() } else { cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join("\n") }
}

/// A slice of cells as it would be written in code.
fn write_cells(cells: &[Cell]) -> String {
    format!("&[{}]", cells.iter().map(|cell| format!("{cell:?}")).collect::<Vec<_>>().join(", "))
}

fn write_ship(ship: &Ship) -> String {
    format!("Ship {{ start: {:?}, length: {}, direction: Direction::{:?} }}", ship.start, ship.length, ship.direction)
}

fn all() -> Vec<Cell> {
    (0..SIZE * SIZE).map(|index| cell(index % SIZE, index / SIZE)).collect()
}

/// The letter of a ship in its fleet, the way draw_sea shows it.
fn describe_ship_in(fleet: Vec<Ship>) -> impl Fn(&Option<Ship>) -> String {
    move |found| match found {
        None => "None".into(),
        Some(found) => match fleet.iter().position(|each| each == found) {
            Some(index) => format!("ship {}", "abcdefghij".chars().nth(index).unwrap_or('?')),
            None => "a ship that isn’t in the fleet".into(),
        },
    }
}

/// What is right and wrong about a fleet.
#[allow(clippy::ptr_arg)]
fn describe_fleet(fleet: &Vec<Ship>) -> String {
    let problems = fleet_problems(fleet);
    let lengths: Vec<String> = fleet.iter().map(|each| each.length.to_string()).collect();
    let problems = if problems.is_empty() { "none off the grid or touching".to_owned() } else { problems.join("\n") };
    format!("{} ships, lengths {}\n{problems}", fleet.len(), lengths.join(" "))
}

const FINE: &str = "5 ships, lengths 5 4 3 3 2\nnone off the grid or touching";

/// Two ships a little apart.
fn pair() -> Vec<Ship> {
    vec![ship(2, 2, 3, Direction::Across), ship(7, 5, 4, Direction::Down)]
}

/// Three ships: across, down and a short one in the top row.
fn trio() -> Vec<Ship> {
    vec![ship(1, 1, 4, Direction::Down), ship(4, 6, 3, Direction::Across), ship(8, 0, 2, Direction::Down)]
}

/// Three ships to sink.
fn targets() -> Vec<Ship> {
    vec![ship(0, 0, 3, Direction::Across), ship(5, 2, 2, Direction::Down), ship(2, 6, 4, Direction::Across)]
}

fn ship_cells(rules: Rules) -> Vec<Check> {
    [ship(2, 3, 3, Direction::Across), ship(7, 5, 4, Direction::Down), ship(0, 0, 2, Direction::Across), ship(9, 8, 5, Direction::Down)]
        .into_iter()
        .map(|each| Check::new(format!("ship_cells({})", write_ship(&each)), move || (rules.ship_cells)(each), describe_cells(&cells_of(&each)), describe_cells))
        .collect()
}

fn fits_on_grid(rules: Rules) -> Vec<Check> {
    let cases = [
        (vec![cell(0, 0), cell(1, 0)], true),
        (vec![cell(9, 7), cell(9, 8), cell(9, 9)], true),
        (vec![cell(8, 4), cell(9, 4), cell(10, 4)], false),
        (vec![cell(3, 9), cell(3, 10)], false),
        (vec![cell(-1, 5), cell(0, 5)], false),
    ];
    cases.into_iter().map(|(cells, expected)| check(format!("fits_on_grid({})", write_cells(&cells)), move || (rules.fits_on_grid)(&cells), expected.to_string())).collect()
}

fn touches_fleet(rules: Rules) -> Vec<Check> {
    let cases = [
        (vec![cell(3, 2)], true),
        (vec![cell(0, 3), cell(1, 3)], true),
        (vec![cell(6, 0), cell(6, 1), cell(6, 2)], false),
        (vec![cell(8, 9), cell(9, 9)], true),
    ];
    let mut checks: Vec<Check> = cases
        .into_iter()
        .map(|(cells, expected)| {
            let drawing = draw_sea(&pair(), &[], &cells);
            check(format!("touches_fleet({}, &fleet)", write_cells(&cells)), move || (rules.touches_fleet)(&cells, &pair()), expected.to_string())
                .with_context("fleet (a, b) and cells (*)", drawing)
        })
        .collect();
    checks.push(check("touches_fleet(&[Cell { col: 0, row: 0 }], &[])", move || (rules.touches_fleet)(&[cell(0, 0)], &[]), "false"));
    checks
}

fn random_fleet(rules: Rules) -> Vec<Check> {
    let twice = move |first: u64, second: u64| move || [(rules.random_fleet)(&mut random_from(first)), (rules.random_fleet)(&mut random_from(second))];
    let same = |pair: &[Vec<Ship>; 2]| if pair[0] == pair[1] { "the same fleet".to_owned() } else { "different fleets".to_owned() };
    vec![
        Check::new("random_fleet(&mut random)", move || (rules.random_fleet)(&mut random_from(1)), FINE, describe_fleet),
        Check::new("random_fleet(&mut || 0.9999)", move || (rules.random_fleet)(&mut || 0.9999), FINE, describe_fleet),
        Check::new("random_fleet(&mut random) twice, with the same random numbers", twice(2, 2), "the same fleet", same),
        Check::new("random_fleet(&mut random) twice, with other random numbers", twice(3, 4), "different fleets", same),
        Check::new(
            "random_fleet(&mut random) for 10 different random numbers",
            move || (0..10).flat_map(|seed| (rules.random_fleet)(&mut random_from(seed + 10))).collect::<Vec<Ship>>(),
            "ships across and ships down",
            |ships| {
                let across = ships.iter().any(|each| each.direction == Direction::Across);
                let down = ships.iter().any(|each| each.direction == Direction::Down);
                match (across, down) {
                    (true, true) => "ships across and ships down",
                    (true, false) => "only ships across",
                    (false, true) => "only ships down",
                    (false, false) => "no ships",
                }
                .to_owned()
            },
        ),
    ]
}

fn has_cell(rules: Rules) -> Vec<Check> {
    let two = vec![cell(2, 3), cell(4, 5)];
    let cases = [(two.clone(), cell(4, 5), true), (two.clone(), cell(2, 3), true), (two.clone(), cell(5, 4), false), (two, cell(2, 5), false), (vec![], cell(0, 0), false)];
    cases
        .into_iter()
        .map(|(cells, find, expected)| check(format!("has_cell({}, {find:?})", write_cells(&cells)), move || (rules.has_cell)(&cells, find), expected.to_string()))
        .collect()
}

fn ship_at(rules: Rules) -> Vec<Check> {
    [(cell(1, 3), "ship a"), (cell(6, 6), "ship b"), (cell(8, 0), "ship c"), (cell(2, 3), "None"), (cell(7, 6), "None")]
        .into_iter()
        .map(|(at, expected)| on_sea(Check::new(format!("ship_at(&fleet, {at:?})"), move || (rules.ship_at)(&trio(), at), expected, describe_ship_in(trio())), &trio(), &[]))
        .collect()
}

fn is_sunk(rules: Rules) -> Vec<Check> {
    let across = ship(3, 4, 3, Direction::Across);
    let down = ship(6, 1, 2, Direction::Down);
    let cases = [
        (across, vec![cell(4, 4), cell(9, 9), cell(5, 4), cell(3, 4)], true),
        (across, vec![cell(3, 4), cell(4, 4)], false),
        (across, vec![], false),
        (down, vec![cell(6, 2), cell(6, 1)], true),
        (down, vec![cell(6, 1), cell(7, 1)], false),
    ];
    cases
        .into_iter()
        .map(|(each, shots, expected)| {
            let call = format!("is_sunk(ship a, &shots), with shots {}", &write_cells(&shots)[1..]);
            on_sea(check(call, { let shots = shots.clone(); move || (rules.is_sunk)(each, &shots) }, expected.to_string()), &[each], &shots)
        })
        .collect()
}

/// The squares of the three targets, and some of them together.
fn shots_of(parts: &[&[Cell]]) -> Vec<Cell> {
    parts.iter().flat_map(|part| part.iter().copied()).collect()
}

fn ships_left(rules: Rules) -> Vec<Check> {
    let ships = targets();
    let [a, b, c] = [cells_of(&ships[0]), cells_of(&ships[1]), cells_of(&ships[2])];
    let cases = [
        (vec![], 3),
        (shots_of(&[&a, &[cell(9, 9)]]), 2),
        (shots_of(&[&c, &[b[0]], &a]), 1),
        (shots_of(&[&b, &c, &a]), 0),
    ];
    let mut checks: Vec<Check> = cases
        .into_iter()
        .map(|(shots, expected)| on_sea(check("ships_left(&fleet, &shots)", { let shots = shots.clone(); move || (rules.ships_left)(&targets(), &shots) }, expected.to_string()), &targets(), &shots))
        .collect();
    checks.push(check("ships_left(&[], &[])", move || (rules.ships_left)(&[], &[]), "0"));
    checks
}

fn fleet_sunk(rules: Rules) -> Vec<Check> {
    let ships = targets();
    let [a, b, c] = [cells_of(&ships[0]), cells_of(&ships[1]), cells_of(&ships[2])];
    let cases = [(shots_of(&[&c, &a, &b]), true), (shots_of(&[&c, &a, &[b[1], cell(9, 0)]]), false), (vec![], false)];
    cases
        .into_iter()
        .map(|(shots, expected)| on_sea(check("fleet_sunk(&fleet, &shots)", { let shots = shots.clone(); move || (rules.fleet_sunk)(&targets(), &shots) }, expected.to_string()), &targets(), &shots))
        .collect()
}

fn computer_shot(rules: Rules) -> Vec<Check> {
    const RANDOMS: [f64; 5] = [0.0, 0.2, 0.4, 0.6, 0.99];
    fn different_squares(cells: &[Option<Cell>]) -> String {
        let count = cells.iter().collect::<HashSet<_>>().len();
        if count == 1 { "the same square every time".to_owned() } else { format!("{count} different squares") }
    }
    let top_rows: Vec<Cell> = all().into_iter().filter(|each| each.row < 8).collect();
    let two_left: Vec<Cell> = all().into_iter().filter(|each| ![cell(3, 4), cell(9, 9)].contains(each)).collect();
    let drawing = draw_grid(|each| if two_left.contains(&each) { 'o' } else { '.' });
    vec![
        Check::new(
            "computer_shot(&[], random), with 5 different random numbers",
            move || RANDOMS.map(|random| (rules.computer_shot)(&[], random)).to_vec(),
            "5 different squares",
            |cells| different_squares(cells),
        ),
        Check::new(
            "computer_shot(&shots, random), with 5 different random numbers, where shots has every square of rows 0 to 7",
            move || RANDOMS.map(|random| (rules.computer_shot)(&top_rows, random)).to_vec(),
            "5 different squares\nall in rows 8 and 9",
            |cells| {
                let bottom = cells.iter().all(|each| each.is_some_and(|each| each.row == 8 || each.row == 9));
                format!("{}\n{} in rows 8 and 9", different_squares(cells), if bottom { "all" } else { "not all" })
            },
        ),
        Check::new(
            "computer_shot(&shots, 0.0) and computer_shot(&shots, 0.99), with 2 squares left",
            { let two_left = two_left.clone(); move || vec![(rules.computer_shot)(&two_left, 0.0), (rules.computer_shot)(&two_left, 0.99)] },
            describe_cells(&vec![cell(3, 4), cell(9, 9)]),
            |cells: &Vec<Option<Cell>>| match cells.iter().copied().collect::<Option<Vec<Cell>>>() {
                Some(found) => describe_cells(&found),
                None => cells.iter().map(|each| format!("{each:?}")).collect::<Vec<_>>().join("\n"),
            },
        )
        .with_context("shots (o)", drawing),
        check("computer_shot(&shots, random), where shots has every square", move || (rules.computer_shot)(&all(), 0.5), "None"),
    ]
}

fn cells_around(rules: Rules) -> Vec<Check> {
    let cases = [
        (cell(4, 5), vec![cell(3, 5), cell(5, 5), cell(4, 4), cell(4, 6)]),
        (cell(0, 0), vec![cell(1, 0), cell(0, 1)]),
        (cell(9, 4), vec![cell(8, 4), cell(9, 3), cell(9, 5)]),
        (cell(6, 9), vec![cell(5, 9), cell(7, 9), cell(6, 8)]),
    ];
    cases.into_iter().map(|(at, expected)| Check::new(format!("cells_around({at:?})"), move || (rules.cells_around)(at), describe_cells(&expected), describe_cells)).collect()
}

/// The steps in the order to take them. Each needs only the ones before it.
pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "ship_cells",
            file: "step01_ship_cells.rs",
            goal: "List the squares a ship covers.",
            hint: "Make an empty Vec with Vec::new(), and a loop for i in 0..ship.length: i counts from 0 up to, but not including, the length. For a ship across, push Cell { col: ship.start.col + i, row: ship.start.row }. For a ship down, add i to the row instead. match ship.direction { Direction::Across => ..., Direction::Down => ... } tells them apart.",
            try_it: "Place your fleet: every ship is as long as it should be. Press Turn, or the R key, to place one down instead of across.",
            checks: ship_cells,
        },
        Step {
            name: "fits_on_grid",
            file: "step02_fits_on_grid.rs",
            goal: "Check that a ship stays on the grid.",
            hint: "cells.iter().all(|cell| ...) is true when your test is true for every cell. A cell is on the grid when its col and its row are both at least 0 and less than SIZE. Or loop, and return false as soon as one is off it.",
            try_it: "Point at the right or bottom edge of your grid: a ship that would stick out turns red and dashed, and won’t go there.",
            checks: fits_on_grid,
        },
        Step {
            name: "touches_fleet",
            file: "step03_touches_fleet.rs",
            goal: "Keep a new ship away from the others.",
            hint: "Three loops, one inside the other: for ship in fleet, for taken in ship_cells(*ship), and for cell in cells. Return true as soon as (cell.col - taken.col).abs() and (cell.row - taken.row).abs() are both 1 or less. After the loops, return false.",
            try_it: "Try to place a ship on another one, or right next to it: it turns red and won’t go there. Ships need water between them, even at the corners.",
            checks: touches_fleet,
        },
        Step {
            name: "random_fleet",
            file: "step04_random_fleet.rs",
            goal: "Put a whole fleet at random places.",
            hint: "(random() * options.len() as f64) as usize is a random position in the Vec options, and options[position] is the ship at that position. Stuck? Follow the numbered plan in the file, one line of it at a time.",
            try_it: "Press Random a few times: your fleet lands somewhere new every time. The computer hides its fleet at random too now.",
            checks: random_fleet,
        },
        Step {
            name: "has_cell",
            file: "step05_has_cell.rs",
            goal: "Find out whether a list has a certain square.",
            hint: "cells.contains(&cell) does it in one go. Or cells.iter().any(|each| each.col == cell.col && each.row == cell.row), which is what contains does for you.",
            try_it: "Start a battle and click a square you fired at before: nothing happens. And the computer moves on from A1 now, along the top row.",
            checks: has_cell,
        },
        Step {
            name: "ship_at",
            file: "step06_ship_at.rs",
            goal: "Find the ship on a square.",
            hint: "Loop with for ship in fleet, and return Some(*ship) for the first one where has_cell(&ship_cells(*ship), cell) is true. After the loop, return None.",
            try_it: "Fire at the enemy waters until you hit something: a hit gets a red marker with a cross. The computer’s hits on your ships show too.",
            checks: ship_at,
        },
        Step {
            name: "is_sunk",
            file: "step07_is_sunk.rs",
            goal: "Find out whether a ship is sunk.",
            hint: "ship_cells(ship).iter().all(|cell| ...) is true when your test is true for every square of the ship. The test: has_cell(shots, *cell).",
            try_it: "Hit every square of an enemy ship: it sinks and shows on their grid, dark red. Its picture beside Enemy waters is crossed out.",
            checks: is_sunk,
        },
        Step {
            name: "ships_left",
            file: "step08_ships_left.rs",
            goal: "Count the ships that are still afloat.",
            hint: "fleet.iter().filter(|ship| ...) keeps the ships for which your test is true. Keep the ones that are not sunk: ! turns true into false and false into true, as in !is_sunk(**ship, shots). Then .count() tells you how many are left.",
            try_it: "Sink a ship: the Their ships counter at the top goes down. Your ships goes down when the computer sinks one of yours.",
            checks: ships_left,
        },
        Step {
            name: "fleet_sunk",
            file: "step09_fleet_sunk.rs",
            goal: "Find out whether a whole fleet is sunk.",
            hint: "fleet.iter().all(|ship| is_sunk(*ship, shots)) is true when every ship is sunk. Or use your ships_left from the step before.",
            try_it: "Sink all five enemy ships to win! The game counts your wins and losses, for each level.",
            checks: fleet_sunk,
        },
        Step {
            name: "computer_shot",
            file: "step10_computer_shot.rs",
            goal: "Let the computer fire at a random free square.",
            hint: "Push every free Cell { col, row } onto a Vec, say free. Then free.get((random * free.len() as f64) as usize).copied() is a random square from it, and None if free is empty.",
            try_it: "Play on Easy: the computer’s shots land all over your grid now. On Hard it fires at every other square, all over the grid too.",
            checks: computer_shot,
        },
        Step {
            name: "cells_around",
            file: "step11_cells_around.rs",
            goal: "List the squares next to a square.",
            hint: "Make the four cells, such as Cell { col: col - 1, row } on the left, then keep the ones on the grid. Your fits_on_grid can tell you: fits_on_grid(&[each]).",
            try_it: "Play on Hard: once the computer hits one of your ships, it fires around the hit and follows the ship until it sinks. Can you still beat it?",
            checks: cells_around,
        },
    ]
}
