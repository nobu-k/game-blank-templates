//! The steps of Bricks, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{
    ball_edges, describe_ball, describe_brick, describe_maybe_brick, describe_rect, describe_rows, num, rect_edges,
};
use crate::model::{
    BRICK_COLS, BRICK_GAP, BRICK_HEIGHT, BRICK_ROWS, BRICK_WIDTH, Ball, Brick, HEIGHT, PADDLE_HEIGHT, PADDLE_WIDTH, PADDLE_Y,
    Rect, WALL_LEFT, WALL_TOP, WIDTH,
};

fn ball(x: f64, y: f64, vx: f64, vy: f64) -> Ball {
    Ball { x, y, vx, vy }
}

/// A check about a ball shows the ball, and the rectangles it meets.
fn about(check: Check, ball: Ball, rects: &[(&str, Rect)]) -> Check {
    let mut check = check.with_context("ball", describe_ball(&ball)).with_context("the edges of the ball", ball_edges(&ball));
    for (label, rect) in rects {
        check = check.with_context(*label, describe_rect(rect)).with_context(format!("the edges of the {label}"), rect_edges(rect));
    }
    check
}

/// A picture of where the ball's middle meets the paddle.
fn landing(check: Check, ball: Ball, paddle: Rect) -> Check {
    let length = 25;
    let at = ((ball.x - paddle.x) / paddle.width * (length - 1) as f64).round().max(0.0) as usize;
    let offset = (ball.x - (paddle.x + paddle.width / 2.0)) / (paddle.width / 2.0);
    check.with_context("ball", describe_ball(&ball)).with_context("paddle", describe_rect(&paddle)).with_context(
        format!("where the ball lands on the paddle (offset {})", num(offset)),
        format!("{}o\n({})", " ".repeat(at + 1), "=".repeat(length)),
    )
}

/// A check whose result is a ball.
fn ball_check(call: String, run: impl Fn() -> Ball + 'static, expected: Ball) -> Check {
    Check::new(call, run, describe_ball(&expected), describe_ball)
}

/// A brick in the top row, a little in from the left wall.
const BRICK: Rect = Rect { x: 100.0, y: 50.0, width: 44.0, height: 18.0 };

fn paddle_at(middle: f64) -> Rect {
    Rect { x: middle - PADDLE_WIDTH / 2.0, y: PADDLE_Y, width: PADDLE_WIDTH, height: PADDLE_HEIGHT }
}

fn wall_brick(row: u32, col: u32) -> Brick {
    Brick {
        row,
        x: WALL_LEFT + col as f64 * (BRICK_WIDTH + BRICK_GAP),
        y: WALL_TOP + row as f64 * (BRICK_HEIGHT + BRICK_GAP),
        width: BRICK_WIDTH,
        height: BRICK_HEIGHT,
    }
}

fn paddle_x(rules: Rules) -> Vec<Check> {
    [
        (240.0, WIDTH, 240.0, ", in the middle"),
        (10.0, WIDTH, 36.0, ", near the left wall"),
        (470.0, WIDTH, 444.0, ", near the right wall"),
        (-100.0, WIDTH, 36.0, ", left of the field"),
        (290.0, 300.0, 264.0, ", on a field 300 wide"),
    ]
    .into_iter()
    .map(|(target, width, expected, where_)| {
        Check::new(format!("paddle_x({target:?}, {width:?}){where_}"), move || (rules.paddle_x)(target, width), num(expected), |x| num(*x))
    })
    .collect()
}

fn move_ball(rules: Rules) -> Vec<Check> {
    let mv = move |start: Ball, seconds: f64, expected: Ball| {
        ball_check(format!("move_ball({}, {seconds:?})", describe_ball(&start)), move || (rules.move_ball)(start, seconds), expected)
    };
    let up_right = ball(100.0, 200.0, 150.0, -200.0);
    vec![
        mv(up_right, 0.5, ball(175.0, 100.0, 150.0, -200.0)),
        mv(up_right, 1.0, ball(250.0, 0.0, 150.0, -200.0)),
        mv(ball(300.0, 50.0, -120.0, 80.0), 0.25, ball(270.0, 70.0, -120.0, 80.0)),
        mv(up_right, 0.0, up_right),
    ]
}

fn bounce_off_walls(rules: Rules) -> Vec<Check> {
    let bounce = move |start: Ball, expected: Ball, where_: &str| {
        about(
            ball_check(format!("bounce_off_walls(ball, {WIDTH:?}), where the ball {where_}"), move || (rules.bounce_off_walls)(start, WIDTH), expected),
            start,
            &[],
        )
    };
    vec![
        bounce(ball(3.0, 180.0, -150.0, -200.0), ball(3.0, 180.0, 150.0, -200.0), "goes into the left wall"),
        bounce(ball(477.0, 180.0, 150.0, 200.0), ball(477.0, 180.0, -150.0, 200.0), "goes into the right wall"),
        bounce(ball(240.0, 4.0, 150.0, -200.0), ball(240.0, 4.0, 150.0, 200.0), "goes into the top"),
        bounce(ball(3.0, 180.0, 150.0, -200.0), ball(3.0, 180.0, 150.0, -200.0), "has turned off the left wall already"),
        bounce(ball(240.0, 358.0, 150.0, 200.0), ball(240.0, 358.0, 150.0, 200.0), "goes out at the bottom"),
    ]
}

fn ball_lost(rules: Rules) -> Vec<Check> {
    let lost = move |start: Ball, height: f64, expected: bool, where_: &str| {
        about(check(format!("ball_lost(ball, {height:?}), where the ball {where_}"), move || (rules.ball_lost)(start, height), format!("{expected:?}")), start, &[])
    };
    vec![
        lost(ball(240.0, 180.0, 0.0, 300.0), HEIGHT, false, "is in the middle"),
        lost(ball(240.0, 362.0, 0.0, 300.0), HEIGHT, false, "is halfway out"),
        lost(ball(240.0, 367.0, 0.0, 300.0), HEIGHT, true, "is just out"),
        lost(ball(240.0, 500.0, 0.0, 300.0), HEIGHT, true, "is far below"),
        lost(ball(100.0, 310.0, 0.0, 300.0), 300.0, true, "is below a field 300 high"),
    ]
}

fn overlaps(rules: Rules) -> Vec<Check> {
    let touch = move |start: Ball, expected: bool, where_: &str| {
        about(
            check(format!("overlaps(ball, brick), where the ball {where_}"), move || (rules.overlaps)(start, BRICK), format!("{expected:?}")),
            start,
            &[("brick", BRICK)],
        )
    };
    vec![
        touch(ball(122.0, 59.0, 0.0, 0.0), true, "is on the brick"),
        touch(ball(122.0, 72.0, 0.0, 0.0), true, "touches it from below"),
        touch(ball(122.0, 75.0, 0.0, 0.0), false, "is just below it"),
        touch(ball(96.0, 59.0, 0.0, 0.0), true, "touches it from the left"),
        touch(ball(151.0, 59.0, 0.0, 0.0), false, "is just right of it"),
    ]
}

fn bounce_off_paddle(rules: Rules) -> Vec<Check> {
    let middle = paddle_at(240.0);
    let bounce = move |start: Ball, paddle: Rect, expected: Ball, where_: &str| {
        landing(
            ball_check(format!("bounce_off_paddle(ball, paddle), where the ball {where_}"), move || (rules.bounce_off_paddle)(start, paddle), expected),
            start,
            paddle,
        )
    };
    let sin60 = 300.0 * (std::f64::consts::PI / 3.0).sin();
    vec![
        bounce(ball(240.0, 325.0, 180.0, 240.0), middle, ball(240.0, 325.0, 0.0, -300.0), "lands in the middle"),
        bounce(ball(276.0, 325.0, 180.0, 240.0), middle, ball(276.0, 325.0, sin60, -150.0), "lands on the right end"),
        bounce(ball(222.0, 325.0, -180.0, 240.0), middle, ball(222.0, 325.0, -150.0, -sin60), "lands halfway to the left end"),
        bounce(
            ball(74.0, 325.0, 0.0, 300.0),
            paddle_at(56.0),
            ball(74.0, 325.0, 150.0, -sin60),
            "lands halfway to the right end of a paddle near the left wall",
        ),
        bounce(ball(240.0, 300.0, 180.0, 240.0), middle, ball(240.0, 300.0, 180.0, 240.0), "is above the paddle"),
    ]
}

fn hit_brick(rules: Rules) -> Vec<Check> {
    let bricks = vec![wall_brick(0, 0), wall_brick(0, 1), wall_brick(1, 1)];
    let listed: Vec<String> = bricks.iter().enumerate().map(|(index, brick)| format!("{index}: {}", describe_brick(brick))).collect();
    let listed = listed.join("\n");
    let hit = move |start: Ball, expected: Option<usize>, where_: &str| {
        let bricks = bricks.clone();
        about(
            check(format!("hit_brick(ball, &bricks), where the ball {where_}"), move || (rules.hit_brick)(start, &bricks), format!("{expected:?}")),
            start,
            &[],
        )
        .with_context("bricks", listed.clone())
    };
    vec![
        hit(ball(240.0, 300.0, 0.0, -300.0), None, "is far below the bricks"),
        hit(ball(72.0, 85.0, 0.0, -300.0), Some(2), "touches brick 2 from below"),
        hit(ball(24.0, 63.0, 0.0, -300.0), Some(0), "touches brick 0 from below"),
        hit(ball(72.0, 60.0, 0.0, -300.0), Some(1), "touches bricks 1 and 2"),
        check("hit_brick(ball, &[]), where no bricks are left", move || (rules.hit_brick)(ball(72.0, 60.0, 0.0, -300.0), &[]), "None"),
    ]
}

fn bounce_off_brick(rules: Rules) -> Vec<Check> {
    let bounce = move |start: Ball, expected: Ball, where_: &str| {
        about(
            ball_check(format!("bounce_off_brick(ball, brick), where the ball {where_}"), move || (rules.bounce_off_brick)(start, BRICK), expected),
            start,
            &[("brick", BRICK)],
        )
    };
    vec![
        bounce(ball(120.0, 73.0, 100.0, -200.0), ball(120.0, 73.0, 100.0, 200.0), "came in from below"),
        bounce(ball(120.0, 45.0, -100.0, 200.0), ball(120.0, 45.0, -100.0, -200.0), "came in from above"),
        bounce(ball(95.0, 59.0, 150.0, -100.0), ball(95.0, 59.0, -150.0, -100.0), "came in from the left"),
        bounce(ball(149.0, 59.0, -150.0, 100.0), ball(149.0, 59.0, 150.0, 100.0), "came in from the right"),
        bounce(ball(97.0, 72.0, 100.0, -200.0), ball(97.0, 72.0, 100.0, 200.0), "hit the bottom left corner, a little more from below"),
    ]
}

fn brick_points(rules: Rules) -> Vec<Check> {
    [(0, 50), (1, 40), (2, 30), (BRICK_ROWS - 1, 10)]
        .into_iter()
        .map(|(row, points)| check(format!("brick_points({row})"), move || (rules.brick_points)(row), points.to_string()))
        .collect()
}

fn build_wall(rules: Rules) -> Vec<Check> {
    let brick_at = move |index: u32, label: &str, expected: Brick| {
        Check::new(
            format!("build_wall().get({index}), {label}"),
            move || (rules.build_wall)().get(index as usize).copied(),
            describe_maybe_brick(&Some(expected)),
            describe_maybe_brick,
        )
    };
    let rows: Vec<String> = (0..BRICK_ROWS).map(|row| format!("row {row}: {BRICK_COLS} bricks, y {}", num(wall_brick(row, 0).y))).collect();
    vec![
        check("build_wall().len()", move || (rules.build_wall)().len(), (BRICK_ROWS * BRICK_COLS).to_string()),
        brick_at(0, "the first brick", wall_brick(0, 0)),
        brick_at(BRICK_COLS, "the first brick of the second row", wall_brick(1, 0)),
        brick_at(BRICK_ROWS * BRICK_COLS - 1, "the last brick", wall_brick(BRICK_ROWS - 1, BRICK_COLS - 1)),
        Check::new("the rows of build_wall()", move || (rules.build_wall)(), rows.join("\n"), |bricks: &Vec<Brick>| describe_rows(bricks)),
    ]
}

fn speed_for(rules: Rules) -> Vec<Check> {
    [(1, 270.0), (2, 300.0), (3, 330.0), (7, 450.0), (20, 450.0)]
        .into_iter()
        .map(|(level, speed)| Check::new(format!("speed_for({level})"), move || (rules.speed_for)(level), num(speed), |x| num(*x)))
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "paddle_x",
            file: "step01_paddle_x.rs",
            goal: "Keep the whole paddle on the field, as close as it gets to where the player points.",
            hint: "a.max(b) gives the bigger of two numbers, so target.max(36.0) is never less than 36. a.min(b) gives the smaller one. Use one after the other, and write PADDLE_WIDTH / 2.0 rather than 36.0.",
            try_it: "Move the mouse over the board, or hold the arrow keys or A D: the paddle stops at the walls, and the ball rides along on it. Launching does nothing yet.",
            checks: paddle_x,
        },
        Step {
            name: "move_ball",
            file: "step02_move_ball.rs",
            goal: "Move the ball on by the time that went by, at its speed.",
            hint: "In seconds, the ball goes ball.vx * seconds to the right. Ball { x: 5.0, ..ball } is a copy of ball with another x.",
            try_it: "Click the board or press Space: the ball flies off! It goes through the bricks and the walls, though, and never comes back. Press New game to try again.",
            checks: move_ball,
        },
        Step {
            name: "bounce_off_walls",
            file: "step03_bounce_off_walls.rs",
            goal: "Turn the ball back where it touches the left wall, the right wall or the top.",
            hint: "Start with let mut vx = ball.vx; and let mut vy = ball.vy;. Then, for example, if ball.x - BALL_RADIUS < 0.0 { vx = vx.abs(); }. At the end, return Ball { vx, vy, ..ball }.",
            try_it: "Launch the ball: it bounces off the walls and the top, but falls straight through the paddle and out at the bottom. Press New game to try again.",
            checks: bounce_off_walls,
        },
        Step {
            name: "ball_lost",
            file: "step04_ball_lost.rs",
            goal: "Find out whether all of the ball has dropped out of the bottom of the field.",
            hint: "The ball is lost when its top edge, ball.y - BALL_RADIUS, is more than height. A comparison such as a > b is already true or false, so you can return it.",
            try_it: "Let the ball fall past the paddle: you lose a life, and a new ball waits on the paddle. Lose all three and the game is over.",
            checks: ball_lost,
        },
        Step {
            name: "overlaps",
            file: "step05_overlaps.rs",
            goal: "Find out whether the ball touches a rectangle, such as the paddle or a brick.",
            hint: "&& means “and”. The ball touches the rectangle when ball.x + BALL_RADIUS > rect.x && ball.x - BALL_RADIUS < rect.x + rect.width, and the same for y and height.",
            try_it: "Catch the ball with the paddle: it bounces back up. Wherever it lands, it goes on the same way, though, so you can’t aim it. It still flies through the bricks.",
            checks: overlaps,
        },
        Step {
            name: "bounce_off_paddle",
            file: "step06_bounce_off_paddle.rs",
            goal: "Send the ball up off the paddle, at an angle set by where it lands.",
            hint: "let offset = (ball.x - middle) / (paddle.width / 2.0); is -1 at the left end and 1 at the right end. Then follow the plan in the file: the angle, the speed, and angle.sin() and angle.cos().",
            try_it: "Catch the ball near an end of the paddle: it goes off to that side. In the middle, it goes straight up. Aim at the bricks! The ball still flies through them.",
            checks: bounce_off_paddle,
        },
        Step {
            name: "hit_brick",
            file: "step07_hit_brick.rs",
            goal: "Find the first brick in the list that the ball touches.",
            hint: "Go through the list with for (index, brick) in bricks.iter().enumerate(), and return Some(index) as soon as overlaps(ball, brick.rect()) is true. After the loop, return None. bricks.iter().position(…) does the same in one line.",
            try_it: "Hit the bricks: they break! The ball ploughs on through the wall, though, and the score stays 0.",
            checks: hit_brick,
        },
        Step {
            name: "bounce_off_brick",
            file: "step08_bounce_off_brick.rs",
            goal: "Send the ball back out of the side of the brick it came in through.",
            hint: "let least = from_left.min(from_right).min(from_top).min(from_bottom);. Then if least == from_left { return Ball { vx: -ball.vx.abs(), ..ball }; }, and the same for the other sides.",
            try_it: "Hit a brick: it breaks, and the ball bounces back. Can you get the ball above the wall? The score still stays 0.",
            checks: bounce_off_brick,
        },
        Step {
            name: "brick_points",
            file: "step09_brick_points.rs",
            goal: "Give more points for bricks higher up: 50 in the top row, 10 in the bottom one.",
            hint: "Count the rows from the bottom: BRICK_ROWS - row is 5 for the top row and 1 for the bottom one. Then multiply by 10.",
            try_it: "Break some bricks: each red brick in the top row is worth 50 points. That top row is still the only one, though.",
            checks: brick_points,
        },
        Step {
            name: "build_wall",
            file: "step10_build_wall.rs",
            goal: "Build the whole wall: five rows of ten bricks.",
            hint: "Put a for loop over the rows around the loop over the columns: for row in 0..BRICK_ROWS { … }. Inside, y is WALL_TOP + row as f64 * (BRICK_HEIGHT + BRICK_GAP), and the brick's row is row.",
            try_it: "Press New game: the whole wall stands there, five rows of bricks. Lower bricks are worth less, down to 10 for purple. Clear them all to reach level 2!",
            checks: build_wall,
        },
        Step {
            name: "speed_for",
            file: "step11_speed_for.rs",
            goal: "Make the ball faster on each level.",
            hint: "240.0 + level as f64 * 30.0 is the speed. a.min(b) gives the smaller of two numbers, so speed.min(450.0) is never more than 450.",
            try_it: "Clear the wall: on level 2 the ball is faster, and faster again on each level after it. How far can you get?",
            checks: speed_for,
        },
    ]
}
