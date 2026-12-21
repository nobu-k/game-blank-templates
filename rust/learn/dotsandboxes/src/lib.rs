//! Your Dots and Boxes functions, one file per step. Open them in order:
//! src/step01_nearest_line.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_nearest_line;
pub mod step02_all_lines;
pub mod step03_is_drawn;
pub mod step04_sides_drawn;
pub mod step05_boxes_of;
pub mod step06_completed_by;
pub mod step07_draw_line;
pub mod step08_scores;
pub mod step09_is_over;
pub mod step10_safe_lines;
pub mod step11_choose_line;

/// The game runs on these: your functions.
pub const RULES: dotsandboxes::Rules = dotsandboxes::Rules {
    nearest_line: step01_nearest_line::nearest_line,
    all_lines: step02_all_lines::all_lines,
    is_drawn: step03_is_drawn::is_drawn,
    sides_drawn: step04_sides_drawn::sides_drawn,
    boxes_of: step05_boxes_of::boxes_of,
    completed_by: step06_completed_by::completed_by,
    draw_line: step07_draw_line::draw_line,
    scores: step08_scores::scores,
    is_over: step09_is_over::is_over,
    safe_lines: step10_safe_lines::safe_lines,
    choose_line: step11_choose_line::choose_line,
};
