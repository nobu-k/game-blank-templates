"""Balls, rectangles and bricks as text, for tests and for the learner's checks."""

from __future__ import annotations

from games.bricks.model import BALL_RADIUS, Ball, Brick, Rect


def num(value) -> str:
    """A number as Python writes a float, rounded to one decimal, so 134.99999
    shows as 135.0, and 135 as 135.0 too."""
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        # Adding 0.0 turns -0.0 into 0.0.
        return repr(round(float(value), 1) + 0.0)
    return repr(value)


def describe_ball(ball) -> str:
    if not isinstance(ball, Ball):
        return repr(ball)
    return f"Ball(x={num(ball.x)}, y={num(ball.y)}, vx={num(ball.vx)}, vy={num(ball.vy)})"


def describe_rect(rect) -> str:
    if not isinstance(rect, Rect):
        return repr(rect)
    name = type(rect).__name__
    row = f", row={rect.row!r}" if isinstance(rect, Brick) else ""
    return f"{name}(x={num(rect.x)}, y={num(rect.y)}, width={num(rect.width)}, height={num(rect.height)}{row})"


def describe_brick(brick) -> str:
    return describe_rect(brick)


def describe_rows(bricks) -> str:
    """How many bricks each row has, and how far down it is."""
    if not isinstance(bricks, (list, tuple)):
        return repr(bricks)
    if not all(isinstance(brick, Brick) for brick in bricks):
        return "a list with things in it that aren't Bricks"
    rows: dict[int, list[Brick]] = {}
    for brick in bricks:
        rows.setdefault(brick.row, []).append(brick)
    lines = []
    for row in sorted(rows):
        in_row = rows[row]
        ys = list(dict.fromkeys(num(brick.y) for brick in in_row))
        lines.append(f"row {row}: {len(in_row)} bricks, y {' and '.join(ys)}")
    return "\n".join(lines) or "no bricks"


def ball_edges(ball: Ball) -> str:
    return (
        f"left {num(ball.x - BALL_RADIUS)}, right {num(ball.x + BALL_RADIUS)}, "
        f"top {num(ball.y - BALL_RADIUS)}, bottom {num(ball.y + BALL_RADIUS)}"
    )


def rect_edges(rect: Rect) -> str:
    return f"left {num(rect.x)}, right {num(rect.x + rect.width)}, top {num(rect.y)}, bottom {num(rect.y + rect.height)}"
