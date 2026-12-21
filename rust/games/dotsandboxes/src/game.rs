//! The logic of Dots and Boxes as small functions, in the order in which the
//! exercises in learn/dotsandboxes build them up. Each is the solution to one exercise.

use crate::model::{Box, Dir, GameState, Line, Owners, Player, Point, Scores};

/// The line closest to point. The game keeps the point on the board: x and y
/// are 0 or more, and less than the number of boxes in a row.
pub fn nearest_line(point: Point) -> Line {
    let across = Line { dir: Dir::Across, col: point.x.floor() as i32, row: point.y.round() as i32 };
    let down = Line { dir: Dir::Down, col: point.x.round() as i32, row: point.y.floor() as i32 };
    if (point.y - f64::from(across.row)).abs() <= (point.x - f64::from(down.col)).abs() { across } else { down }
}

/// Every line on a board of size × size boxes.
pub fn all_lines(size: i32) -> Vec<Line> {
    let mut lines = Vec::new();
    for row in 0..=size {
        for col in 0..=size {
            if col < size {
                lines.push(Line { dir: Dir::Across, col, row });
            }
            if row < size {
                lines.push(Line { dir: Dir::Down, col, row });
            }
        }
    }
    lines
}

/// Whether lines has a line with the same direction, column and row.
pub fn is_drawn(lines: &[Line], line: Line) -> bool {
    lines.contains(&line)
}

/// How many of the four sides of box b are drawn.
pub fn sides_drawn(lines: &[Line], b: Box) -> usize {
    let Box { col, row } = b;
    let sides = [
        Line { dir: Dir::Across, col, row },
        Line { dir: Dir::Across, col, row: row + 1 },
        Line { dir: Dir::Down, col, row },
        Line { dir: Dir::Down, col: col + 1, row },
    ];
    sides.into_iter().filter(|&side| is_drawn(lines, side)).count()
}

/// The one or two boxes that line is a side of.
pub fn boxes_of(line: Line, size: i32) -> Vec<Box> {
    let Line { dir, col, row } = line;
    let boxes = match dir {
        Dir::Across => [Box { col, row: row - 1 }, Box { col, row }],
        Dir::Down => [Box { col: col - 1, row }, Box { col, row }],
    };
    boxes.into_iter().filter(|b| b.col >= 0 && b.col < size && b.row >= 0 && b.row < size).collect()
}

/// The boxes that line completes: those with three sides drawn already.
pub fn completed_by(lines: &[Line], line: Line, size: i32) -> Vec<Box> {
    boxes_of(line, size).into_iter().filter(|&b| sides_drawn(lines, b) == 3).collect()
}

/// The game after the player whose turn it is draws line. They get every box
/// the line completes, and if there is one, they draw again. Otherwise it's
/// the other player's turn. It owns the state it gets, so it may change it
/// and give it back.
pub fn draw_line(state: GameState, line: Line) -> GameState {
    let boxes = completed_by(&state.lines, line, state.size);
    let mut state = state;
    for b in &boxes {
        state.owners[b.row as usize][b.col as usize] = Some(state.turn);
    }
    state.lines.push(line);
    if boxes.is_empty() {
        state.turn = if state.turn == Player::Blue { Player::Red } else { Player::Blue };
    }
    state
}

/// How many boxes each player owns.
pub fn scores(owners: &Owners) -> Scores {
    let mut scores = Scores { blue: 0, red: 0 };
    for owner in owners.iter().flatten() {
        match owner {
            Some(Player::Blue) => scores.blue += 1,
            Some(Player::Red) => scores.red += 1,
            None => {}
        }
    }
    scores
}

/// Whether the game is over: every line is drawn.
pub fn is_over(state: &GameState) -> bool {
    state.lines.len() == all_lines(state.size).len()
}

/// The lines that are free and don't draw the third side of any box.
pub fn safe_lines(lines: &[Line], size: i32) -> Vec<Line> {
    all_lines(size)
        .into_iter()
        .filter(|&line| !is_drawn(lines, line) && boxes_of(line, size).into_iter().all(|b| sides_drawn(lines, b) < 2))
        .collect()
}

/// The computer's line on Medium, picked at random from the lines that take a
/// box. If there are none, from the safe lines, and if there are none of
/// those either, from all free lines. None once every line is drawn.
/// random is from 0 up to, but not including, 1.
pub fn choose_line(state: &GameState, random: f64) -> Option<Line> {
    let (lines, size) = (&state.lines, state.size);
    let free: Vec<Line> = all_lines(size).into_iter().filter(|&line| !is_drawn(lines, line)).collect();
    let taking: Vec<Line> = free.iter().copied().filter(|&line| !completed_by(lines, line, size).is_empty()).collect();
    let safe = safe_lines(lines, size);
    let choices = if !taking.is_empty() {
        taking
    } else if !safe.is_empty() {
        safe
    } else {
        free
    };
    choices.get((random * choices.len() as f64) as usize).copied()
}
