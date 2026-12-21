"""The steps of Bricks, in order, with the checks that tell when each one works."""

from __future__ import annotations

import math

from games.bricks.drawing import ball_edges, describe_ball, describe_brick, describe_rect, describe_rows, num, rect_edges
from games.bricks.model import (
    BRICK_COLS,
    BRICK_GAP,
    BRICK_HEIGHT,
    BRICK_ROWS,
    BRICK_WIDTH,
    HEIGHT,
    PADDLE_HEIGHT,
    PADDLE_WIDTH,
    PADDLE_Y,
    WALL_LEFT,
    WALL_TOP,
    WIDTH,
    Ball,
    Brick,
    Rect,
)
from games.shared.checks import Step, check


def ball(x, y, vx, vy) -> Ball:
    return Ball(float(x), float(y), float(vx), float(vy))


def about(ball: Ball, rects=()):
    """What a check about a ball shows: the ball, and the rectangles it meets."""
    context = [("ball", describe_ball(ball)), ("the edges of the ball", ball_edges(ball))]
    for label, rect in rects:
        context += [(label, describe_rect(rect)), (f"the edges of the {label}", rect_edges(rect))]
    return context


def landing(ball: Ball, paddle: Rect):
    """A picture of where the ball's middle meets the paddle."""
    length = 25
    at = round((ball.x - paddle.x) / paddle.width * (length - 1))
    offset = (ball.x - (paddle.x + paddle.width / 2)) / (paddle.width / 2)
    return [
        ("ball", describe_ball(ball)),
        ("paddle", describe_rect(paddle)),
        (f"where the ball lands on the paddle (offset {num(offset)})", " " * (max(at, 0) + 1) + "o\n(" + "=" * length + ")"),
    ]


#: A brick in the top row, a little in from the left wall.
BRICK = Rect(100.0, 50.0, 44.0, 18.0)


def paddle_at(middle: float) -> Rect:
    return Rect(middle - PADDLE_WIDTH / 2, PADDLE_Y, PADDLE_WIDTH, PADDLE_HEIGHT)


def wall_brick(row: int, col: int) -> Brick:
    return Brick(
        x=WALL_LEFT + col * (BRICK_WIDTH + BRICK_GAP),
        y=WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP),
        width=BRICK_WIDTH,
        height=BRICK_HEIGHT,
        row=row,
    )


def paddle_x_checks(rules):
    def at(target, width, expected, where=""):
        return check(f"paddle_x({target}, {width}){where}", lambda: rules.paddle_x(target, width), num(expected), num)

    return [
        at(240, 480, 240, ", in the middle"),
        at(10, 480, 36, ", near the left wall"),
        at(470, 480, 444, ", near the right wall"),
        at(-100, 480, 36, ", left of the field"),
        at(290, 300, 264, ", on a field 300 wide"),
    ]


def move_ball_checks(rules):
    def move(start, seconds, expected):
        return check(
            f"move_ball({describe_ball(start)}, {seconds})",
            lambda: rules.move_ball(start, seconds),
            describe_ball(expected),
            describe_ball,
        )

    up_right = ball(100, 200, 150, -200)

    def unchanged():
        before = ball(100, 200, 150, -200)
        rules.move_ball(before, 0.5)
        return before

    return [
        move(up_right, 0.5, ball(175, 100, 150, -200)),
        move(up_right, 1, ball(250, 0, 150, -200)),
        move(ball(300, 50, -120, 80), 0.25, ball(270, 70, -120, 80)),
        move(up_right, 0, up_right),
        check(
            f"ball after move_ball(ball, 0.5), where ball is {describe_ball(up_right)}",
            unchanged,
            describe_ball(up_right),
            describe_ball,
        ),
    ]


def bounce_off_walls_checks(rules):
    def bounce(start, expected, where):
        return check(
            f"bounce_off_walls(ball, {WIDTH:g}), where the ball {where}",
            lambda: rules.bounce_off_walls(start, WIDTH),
            describe_ball(expected),
            describe_ball,
            about(start),
        )

    return [
        bounce(ball(3, 180, -150, -200), ball(3, 180, 150, -200), "goes into the left wall"),
        bounce(ball(477, 180, 150, 200), ball(477, 180, -150, 200), "goes into the right wall"),
        bounce(ball(240, 4, 150, -200), ball(240, 4, 150, 200), "goes into the top"),
        bounce(ball(3, 180, 150, -200), ball(3, 180, 150, -200), "has turned off the left wall already"),
        bounce(ball(240, 358, 150, 200), ball(240, 358, 150, 200), "goes out at the bottom"),
    ]


def ball_lost_checks(rules):
    def lost(start, height, expected, where):
        return check(
            f"ball_lost(ball, {height:g}), where the ball {where}",
            lambda: rules.ball_lost(start, height),
            repr(expected),
            repr,
            about(start),
        )

    return [
        lost(ball(240, 180, 0, 300), HEIGHT, False, "is in the middle"),
        lost(ball(240, 362, 0, 300), HEIGHT, False, "is halfway out"),
        lost(ball(240, 367, 0, 300), HEIGHT, True, "is just out"),
        lost(ball(240, 500, 0, 300), HEIGHT, True, "is far below"),
        lost(ball(100, 310, 0, 300), 300.0, True, "is below a field 300 high"),
    ]


def overlaps_checks(rules):
    def touch(start, expected, where):
        return check(
            f"overlaps(ball, brick), where the ball {where}",
            lambda: rules.overlaps(start, BRICK),
            repr(expected),
            repr,
            about(start, [("brick", BRICK)]),
        )

    return [
        touch(ball(122, 59, 0, 0), True, "is on the brick"),
        touch(ball(122, 72, 0, 0), True, "touches it from below"),
        touch(ball(122, 75, 0, 0), False, "is just below it"),
        touch(ball(96, 59, 0, 0), True, "touches it from the left"),
        touch(ball(151, 59, 0, 0), False, "is just right of it"),
    ]


def bounce_off_paddle_checks(rules):
    middle = paddle_at(240)

    def bounce(start, paddle, expected, where):
        return check(
            f"bounce_off_paddle(ball, paddle), where the ball {where}",
            lambda: rules.bounce_off_paddle(start, paddle),
            describe_ball(expected),
            describe_ball,
            landing(start, paddle),
        )

    sin60 = 300 * math.sin(math.pi / 3)
    return [
        bounce(ball(240, 325, 180, 240), middle, ball(240, 325, 0, -300), "lands in the middle"),
        bounce(ball(276, 325, 180, 240), middle, ball(276, 325, sin60, -150), "lands on the right end"),
        bounce(ball(222, 325, -180, 240), middle, ball(222, 325, -150, -sin60), "lands halfway to the left end"),
        bounce(
            ball(74, 325, 0, 300),
            paddle_at(56),
            ball(74, 325, 150, -sin60),
            "lands halfway to the right end of a paddle near the left wall",
        ),
        bounce(ball(240, 300, 180, 240), middle, ball(240, 300, 180, 240), "is above the paddle"),
    ]


def hit_brick_checks(rules):
    bricks = [wall_brick(0, 0), wall_brick(0, 1), wall_brick(1, 1)]
    listed = "\n".join(f"{index}: {describe_brick(brick)}" for index, brick in enumerate(bricks))

    def hit(start, expected, where):
        return check(
            f"hit_brick(ball, bricks), where the ball {where}",
            lambda: rules.hit_brick(start, list(bricks)),
            repr(expected),
            repr,
            [*about(start), ("bricks", listed)],
        )

    return [
        hit(ball(240, 300, 0, -300), None, "is far below the bricks"),
        hit(ball(72, 85, 0, -300), 2, "touches brick 2 from below"),
        hit(ball(24, 63, 0, -300), 0, "touches brick 0 from below"),
        hit(ball(72, 60, 0, -300), 1, "touches bricks 1 and 2"),
        check("hit_brick(ball, []), where no bricks are left", lambda: rules.hit_brick(ball(72, 60, 0, -300), []), "None"),
    ]


def bounce_off_brick_checks(rules):
    def bounce(start, expected, where):
        return check(
            f"bounce_off_brick(ball, brick), where the ball {where}",
            lambda: rules.bounce_off_brick(start, BRICK),
            describe_ball(expected),
            describe_ball,
            about(start, [("brick", BRICK)]),
        )

    return [
        bounce(ball(120, 73, 100, -200), ball(120, 73, 100, 200), "came in from below"),
        bounce(ball(120, 45, -100, 200), ball(120, 45, -100, -200), "came in from above"),
        bounce(ball(95, 59, 150, -100), ball(95, 59, -150, -100), "came in from the left"),
        bounce(ball(149, 59, -150, 100), ball(149, 59, 150, 100), "came in from the right"),
        bounce(ball(97, 72, 100, -200), ball(97, 72, 100, 200), "hit the bottom left corner, a little more from below"),
    ]


def brick_points_checks(rules):
    return [
        check(f"brick_points({row})", lambda row=row: rules.brick_points(row), repr(points))
        for row, points in [(0, 50), (1, 40), (2, 30), (BRICK_ROWS - 1, 10)]
    ]


def build_wall_checks(rules):
    last = BRICK_ROWS * BRICK_COLS - 1
    rows = "\n".join(f"row {row}: {BRICK_COLS} bricks, y {num(wall_brick(row, 0).y)}" for row in range(BRICK_ROWS))
    return [
        check("len(build_wall())", lambda: len(rules.build_wall()), repr(BRICK_ROWS * BRICK_COLS)),
        check("build_wall()[0], the first brick", lambda: rules.build_wall()[0], describe_brick(wall_brick(0, 0)), describe_brick),
        check(
            f"build_wall()[{BRICK_COLS}], the first brick of the second row",
            lambda: rules.build_wall()[BRICK_COLS],
            describe_brick(wall_brick(1, 0)),
            describe_brick,
        ),
        check(
            f"build_wall()[{last}], the last brick",
            lambda: rules.build_wall()[last],
            describe_brick(wall_brick(BRICK_ROWS - 1, BRICK_COLS - 1)),
            describe_brick,
        ),
        check("the rows of build_wall()", lambda: rules.build_wall(), rows, describe_rows),
    ]


def speed_for_checks(rules):
    return [
        check(f"speed_for({level})", lambda level=level: rules.speed_for(level), num(speed), num)
        for level, speed in [(1, 270), (2, 300), (3, 330), (7, 450), (20, 450)]
    ]


STEPS = [
    Step("paddle_x", "step01_paddle_x.py", "Keep the whole paddle on the field, as close as it gets to where the player points.",
         "max(a, b) gives the bigger of two numbers, so max(target, 36) is never less than 36. min(a, b) gives the smaller one. Use one inside the other, and write PADDLE_WIDTH / 2 rather than 36.",
         "Move the mouse over the board, or hold the arrow keys or A D: the paddle stops at the walls, and the ball rides along on it. Launching does nothing yet.",
         paddle_x_checks),
    Step("move_ball", "step02_move_ball.py", "Move the ball on by the time that went by, at its speed.",
         "In seconds, the ball goes ball.vx * seconds to the right. replace(ball, x=5) is a copy of ball with another x.",
         "Click the board or press Space: the ball flies off! It goes through the bricks and the walls, though, and never comes back. Press New game to try again.",
         move_ball_checks),
    Step("bounce_off_walls", "step03_bounce_off_walls.py", "Turn the ball back where it touches the left wall, the right wall or the top.",
         "Start with vx = ball.vx and vy = ball.vy. Then, for example, if ball.x - BALL_RADIUS < 0: vx = abs(vx). At the end, return replace(ball, vx=vx, vy=vy).",
         "Launch the ball: it bounces off the walls and the top, but falls straight through the paddle and out at the bottom. Press New game to try again.",
         bounce_off_walls_checks),
    Step("ball_lost", "step04_ball_lost.py", "Find out whether all of the ball has dropped out of the bottom of the field.",
         "The ball is lost when its top edge, ball.y - BALL_RADIUS, is more than height. A comparison such as a > b is already True or False, so you can return it.",
         "Let the ball fall past the paddle: you lose a life, and a new ball waits on the paddle. Lose all three and the game is over.",
         ball_lost_checks),
    Step("overlaps", "step05_overlaps.py", "Find out whether the ball touches a rectangle, such as the paddle or a brick.",
         "and means “and”. The ball touches the rectangle when ball.x + BALL_RADIUS > rect.x and ball.x - BALL_RADIUS < rect.x + rect.width, and the same for y and height.",
         "Catch the ball with the paddle: it bounces back up. Wherever it lands, it goes on the same way, though, so you can’t aim it. It still flies through the bricks.",
         overlaps_checks),
    Step("bounce_off_paddle", "step06_bounce_off_paddle.py", "Send the ball up off the paddle, at an angle set by where it lands.",
         "offset = (ball.x - middle) / (paddle.width / 2) is -1 at the left end and 1 at the right end. Then follow the plan in the file: the angle, the speed, and math.sin and math.cos.",
         "Catch the ball near an end of the paddle: it goes off to that side. In the middle, it goes straight up. Aim at the bricks! The ball still flies through them.",
         bounce_off_paddle_checks),
    Step("hit_brick", "step07_hit_brick.py", "Find the first brick in the list that the ball touches.",
         "Go through the list with for index, brick in enumerate(bricks):, and return index as soon as overlaps(ball, brick) is True. After the loop, return None.",
         "Hit the bricks: they break! The ball ploughs on through the wall, though, and the score stays 0.",
         hit_brick_checks),
    Step("bounce_off_brick", "step08_bounce_off_brick.py", "Send the ball back out of the side of the brick it came in through.",
         "least = min(from_left, from_right, from_top, from_bottom). Then if least == from_left: return replace(ball, vx=-abs(ball.vx)), and the same for the other sides.",
         "Hit a brick: it breaks, and the ball bounces back. Can you get the ball above the wall? The score still stays 0.",
         bounce_off_brick_checks),
    Step("brick_points", "step09_brick_points.py", "Give more points for bricks higher up: 50 in the top row, 10 in the bottom one.",
         "Count the rows from the bottom: BRICK_ROWS - row is 5 for the top row and 1 for the bottom one. Then multiply by 10.",
         "Break some bricks: each red brick in the top row is worth 50 points. That top row is still the only one, though.",
         brick_points_checks),
    Step("build_wall", "step10_build_wall.py", "Build the whole wall: five rows of ten bricks.",
         "Put a for loop over the rows around the loop over the columns: for row in range(BRICK_ROWS):. Inside, y is WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP).",
         "Press New game: the whole wall stands there, five rows of bricks. Lower bricks are worth less, down to 10 for purple. Clear them all to reach level 2!",
         build_wall_checks),
    Step("speed_for", "step11_speed_for.py", "Make the ball faster on each level.",
         "240 + level * 30 is the speed. min(a, b) gives the smaller of two numbers, so min(speed, 450) is never more than 450.",
         "Clear the wall: on level 2 the ball is faster, and faster again on each level after it. How far can you get?",
         speed_for_checks),
]
