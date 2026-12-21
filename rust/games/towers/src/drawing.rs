//! Pegs and moves as text, for tests and for the learner's checks.

use crate::model::Move;

/// A picture of the pegs from the side, as the screen shows them: each disc
/// is its number, and | is the bare peg.
///
/// ```text
///  1   |   |
///  2   |   |
///  3   |   |
/// --- --- ---
/// ```
pub fn draw_pegs(pegs: &[Vec<u32>]) -> String {
    let height = pegs.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let mut rows = Vec::new();
    for level in (0..height).rev() {
        let row: Vec<String> = pegs
            .iter()
            .map(|peg| format!("{:>2} ", peg.get(level).map_or("|".to_owned(), |disc| disc.to_string())))
            .collect();
        rows.push(row.join(" ").trim_end().to_owned());
    }
    rows.push(vec!["---"; pegs.len()].join(" "));
    rows.join("\n")
}

/// Pegs as Rust writes them in code: vec![vec![3, 2], vec![1], vec![]].
pub fn pegs_in_code(pegs: &[Vec<u32>]) -> String {
    let each: Vec<String> = pegs
        .iter()
        .map(|peg| format!("vec![{}]", peg.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")))
        .collect();
    format!("vec![{}]", each.join(", "))
}

/// One move per line, in order, and how many there are.
pub fn describe_moves(moves: &[Move]) -> String {
    if moves.is_empty() {
        return "[] (no moves)".to_owned();
    }
    let mut lines: Vec<String> = moves.iter().map(|each| format!("{each:?}")).collect();
    lines.push(format!("({})", kit::ui::count(moves.len(), "move")));
    lines.join("\n")
}
