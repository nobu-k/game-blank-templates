//! Games drawn as text, for the learner's checks and the tests. Nothing here
//! uses the functions in game.rs, so a check can never be wrong because a step is.

use crate::model::{Box, Dir, GameState, Line, Owners, Player};

/// Builds a game from a drawing that looks like the board:
///
/// ```text
/// ·───·───·
/// │ B │
/// ·───·   ·
///     │ R
/// ·   ·───·
/// ```
///
/// · are the dots, ─── and │ the lines that are drawn, and B or R the owner
/// of a box: blue or red. The number of dots in the top row sets the size.
/// Rows may be indented and may leave out spaces at the end.
pub fn game_from(drawing: &str, turn: Player) -> GameState {
    let mut rows: Vec<&str> = drawing.split('\n').collect();
    while rows.first().is_some_and(|row| row.trim().is_empty()) {
        rows.remove(0);
    }
    while rows.last().is_some_and(|row| row.trim().is_empty()) {
        rows.pop();
    }
    let first: Vec<char> = rows.first().map(|row| row.chars().collect()).unwrap_or_default();
    let indent = first.iter().position(|&c| c == '·').unwrap_or(0);
    let text: Vec<Vec<char>> = rows.iter().map(|row| row.chars().skip(indent).collect()).collect();
    let size = text.first().map_or(0, |row| row.iter().filter(|&&c| c == '·').count() as i32 - 1).max(0);

    let at = |chars: &Vec<char>, index: i32| chars.get(index as usize).copied().unwrap_or(' ');
    let mut lines = Vec::new();
    let mut owners: Owners = vec![vec![None; size as usize]; size as usize];
    for (index, chars) in text.iter().enumerate() {
        let row = index as i32 / 2;
        if index % 2 == 0 {
            for col in 0..size {
                if (1..4).any(|offset| at(chars, 4 * col + offset) == '─') {
                    lines.push(Line { dir: Dir::Across, col, row });
                }
            }
            continue;
        }
        for col in 0..=size {
            if at(chars, 4 * col) == '│' {
                lines.push(Line { dir: Dir::Down, col, row });
            }
            if col < size && row < size {
                let owner = match at(chars, 4 * col + 2) {
                    'B' => Some(Player::Blue),
                    'R' => Some(Player::Red),
                    _ => None,
                };
                owners[row as usize][col as usize] = owner;
            }
        }
    }
    GameState { size, lines, owners, turn }
}

/// Builds the owners from a drawing such as "B R . / . . R", top row first.
pub fn owners_from(drawing: &str) -> Owners {
    drawing
        .split('/')
        .map(|row| {
            row.split_whitespace()
                .map(|owner| match owner {
                    "B" => Some(Player::Blue),
                    "R" => Some(Player::Red),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

/// Draws owners the way owners_from reads them, one row per line.
pub fn draw_owners(owners: &Owners) -> String {
    let rows: Vec<String> = owners
        .iter()
        .map(|row| {
            let names: Vec<&str> = row
                .iter()
                .map(|owner| match owner {
                    Some(Player::Blue) => "B",
                    Some(Player::Red) => "R",
                    None => ".",
                })
                .collect();
            names.join(" ")
        })
        .collect();
    rows.join("\n")
}

/// Whether lines has a line equal to line.
pub fn has_line(lines: &[Line], line: Line) -> bool {
    lines.contains(&line)
}

/// The four sides of a box.
pub fn sides_of(b: Box) -> [Line; 4] {
    let Box { col, row } = b;
    [
        Line { dir: Dir::Across, col, row },
        Line { dir: Dir::Across, col, row: row + 1 },
        Line { dir: Dir::Down, col, row },
        Line { dir: Dir::Down, col: col + 1, row },
    ]
}

/// The boxes on either side of a line that are on the board.
pub fn boxes_beside(line: Line, size: i32) -> Vec<Box> {
    let Line { dir, col, row } = line;
    let boxes = match dir {
        Dir::Across => [Box { col, row: row - 1 }, Box { col, row }],
        Dir::Down => [Box { col: col - 1, row }, Box { col, row }],
    };
    boxes.into_iter().filter(|b| b.col >= 0 && b.row >= 0 && b.col < size && b.row < size).collect()
}

pub fn count_sides(lines: &[Line], b: Box) -> usize {
    sides_of(b).into_iter().filter(|&side| has_line(lines, side)).count()
}

/// The owner of a box, or None where owners has no such box.
pub fn owner_at(owners: &Owners, row: i32, col: i32) -> Option<Player> {
    let (row, col) = (usize::try_from(row).ok()?, usize::try_from(col).ok()?);
    owners.get(row)?.get(col).copied().flatten()
}

/// Draws a board the way game_from reads it. line can point out one line,
/// drawn as ═══ or ║, and b one box, which gets a ?.
pub fn draw_board(size: i32, lines: &[Line], owners: Option<&Owners>, line: Option<Line>, b: Option<Box>) -> String {
    let mut rows = Vec::new();
    for row in 0..=size {
        let mut dots = String::from("·");
        for col in 0..size {
            let each = Line { dir: Dir::Across, col, row };
            dots += if line == Some(each) {
                "═══"
            } else if has_line(lines, each) {
                "───"
            } else {
                "   "
            };
            dots += "·";
        }
        rows.push(dots);
        if row == size {
            break;
        }
        let mut boxes = String::new();
        for col in 0..=size {
            let each = Line { dir: Dir::Down, col, row };
            boxes += if line == Some(each) {
                "║"
            } else if has_line(lines, each) {
                "│"
            } else {
                " "
            };
            if col == size {
                break;
            }
            let name = match owners.and_then(|owners| owner_at(owners, row, col)) {
                _ if b == Some(Box { col, row }) => "?",
                Some(Player::Blue) => "B",
                Some(Player::Red) => "R",
                None => " ",
            };
            boxes += &format!(" {name} ");
        }
        rows.push(boxes);
    }
    rows.iter().map(|row| row.trim_end()).collect::<Vec<_>>().join("\n")
}

/// Draws a game the way game_from reads it, with one line or box marked.
pub fn draw(game: &GameState, line: Option<Line>, b: Option<Box>) -> String {
    draw_board(game.size, &game.lines, Some(&game.owners), line, b)
}

/// Lines drawn on an empty board, and how many there are.
pub fn draw_lines(lines: &[Line], size: i32) -> String {
    let count = if lines.len() == 1 { "1 line".to_owned() } else { format!("{} lines", lines.len()) };
    format!("{}\n({count})", draw_board(size, lines, None, None, None))
}

/// A game as a drawing and whose turn it is, for the checks.
pub fn describe_game(game: &GameState) -> String {
    format!("{}\nturn: {:?}", draw(game, None, None), game.turn)
}
