//! Balls, rectangles and bricks as text, for tests and for the learner's checks.

use crate::model::{BALL_RADIUS, Ball, Brick, Rect};

/// A number as Rust prints an f64, rounded to one decimal, so 134.99999 shows
/// as 135.0.
pub fn num(value: f64) -> String {
    // Adding 0.0 turns -0.0 into 0.0.
    let rounded = (value * 10.0).round() / 10.0 + 0.0;
    format!("{rounded:?}")
}

pub fn describe_ball(ball: &Ball) -> String {
    format!("Ball {{ x: {}, y: {}, vx: {}, vy: {} }}", num(ball.x), num(ball.y), num(ball.vx), num(ball.vy))
}

pub fn describe_rect(rect: &Rect) -> String {
    format!("Rect {{ x: {}, y: {}, width: {}, height: {} }}", num(rect.x), num(rect.y), num(rect.width), num(rect.height))
}

pub fn describe_brick(brick: &Brick) -> String {
    format!(
        "Brick {{ row: {}, x: {}, y: {}, width: {}, height: {} }}",
        brick.row,
        num(brick.x),
        num(brick.y),
        num(brick.width),
        num(brick.height)
    )
}

/// Some(brick) or None, the way {:?} would write it.
pub fn describe_maybe_brick(brick: &Option<Brick>) -> String {
    match brick {
        Some(brick) => format!("Some({})", describe_brick(brick)),
        None => "None".to_owned(),
    }
}

/// How many bricks each row has, and how far down it is.
pub fn describe_rows(bricks: &[Brick]) -> String {
    let mut rows: Vec<u32> = bricks.iter().map(|brick| brick.row).collect();
    rows.sort_unstable();
    rows.dedup();
    let lines: Vec<String> = rows
        .iter()
        .map(|&row| {
            let in_row: Vec<&Brick> = bricks.iter().filter(|brick| brick.row == row).collect();
            let mut ys: Vec<String> = Vec::new();
            for brick in &in_row {
                let y = num(brick.y);
                if !ys.contains(&y) {
                    ys.push(y);
                }
            }
            format!("row {row}: {} bricks, y {}", in_row.len(), ys.join(" and "))
        })
        .collect();
    if lines.is_empty() { "no bricks".to_owned() } else { lines.join("\n") }
}

pub fn ball_edges(ball: &Ball) -> String {
    format!(
        "left {}, right {}, top {}, bottom {}",
        num(ball.x - BALL_RADIUS),
        num(ball.x + BALL_RADIUS),
        num(ball.y - BALL_RADIUS),
        num(ball.y + BALL_RADIUS)
    )
}

pub fn rect_edges(rect: &Rect) -> String {
    format!("left {}, right {}, top {}, bottom {}", num(rect.x), num(rect.x + rect.width), num(rect.y), num(rect.y + rect.height))
}
