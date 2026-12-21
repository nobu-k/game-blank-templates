import {
  BALL_RADIUS,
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
} from '../../src/games/bricks/types.ts'
import type { Ball, Brick, Rect } from '../../src/games/bricks/types.ts'
import { check } from '../check.ts'
import type { Check, Step } from '../check.ts'

type Game = typeof import('../../src/games/bricks/game.ts')

/** A number rounded to one decimal, so 134.99999 shows as 135. */
const num = (value: unknown) =>
  typeof value === 'number' ? String(Math.round(value * 10) / 10) : String(value)

const describeBall = (ball: Ball) =>
  `{ x: ${num(ball.x)}, y: ${num(ball.y)}, vx: ${num(ball.vx)}, vy: ${num(ball.vy)} }`

const describeRect = (rect: Rect) =>
  `{ x: ${num(rect.x)}, y: ${num(rect.y)}, width: ${num(rect.width)}, height: ${num(rect.height)} }`

const describeBrick = (brick: Brick) =>
  `{ row: ${num(brick.row)}, x: ${num(brick.x)}, y: ${num(brick.y)}, width: ${num(brick.width)}, height: ${num(brick.height)} }`

/** How many bricks each row has, and how far down it is. */
function describeRows(bricks: readonly Brick[]): string {
  const rows = new Map<number, Brick[]>()
  for (const brick of bricks) {
    rows.set(brick.row, [...(rows.get(brick.row) ?? []), brick])
  }
  const lines = [...rows.keys()]
    .sort((a, b) => a - b)
    .map((row) => {
      const inRow = rows.get(row) ?? []
      const ys = [...new Set(inRow.map((brick) => num(brick.y)))]
      return `row ${row}: ${inRow.length} bricks, y ${ys.join(' and ')}`
    })
  return lines.join('\n') || 'no bricks'
}

const ballEdges = ({ x, y }: Ball) =>
  `left ${x - BALL_RADIUS}, right ${x + BALL_RADIUS}, top ${y - BALL_RADIUS}, bottom ${y + BALL_RADIUS}`

const rectEdges = ({ x, y, width, height }: Rect) =>
  `left ${x}, right ${x + width}, top ${y}, bottom ${y + height}`

/** What a check about a ball shows: the ball, and the rectangles it meets. */
function about(
  ball: Ball,
  rects: [label: string, rect: Rect][] = [],
): Check['context'] {
  return [
    { label: 'ball', text: describeBall(ball) },
    { label: 'the edges of the ball', text: ballEdges(ball) },
    ...rects.flatMap(([label, rect]) => [
      { label, text: describeRect(rect) },
      { label: `the edges of the ${label}`, text: rectEdges(rect) },
    ]),
  ]
}

/** A picture of where the ball's middle meets the paddle. */
function landing(ball: Ball, paddle: Rect): Check['context'] {
  const length = 25
  const at = Math.round(((ball.x - paddle.x) / paddle.width) * (length - 1))
  const offset = (ball.x - (paddle.x + paddle.width / 2)) / (paddle.width / 2)
  return [
    { label: 'ball', text: describeBall(ball) },
    { label: 'paddle', text: describeRect(paddle) },
    {
      label: `where the ball lands on the paddle (offset ${num(offset)})`,
      text: `${' '.repeat(Math.max(at, 0) + 1)}o\n(${'='.repeat(length)})`,
    },
  ]
}

const ball = (x: number, y: number, vx: number, vy: number): Ball => ({
  x,
  y,
  vx,
  vy,
})

/** A brick in the top row, a little in from the left wall. */
const brick: Rect = { x: 100, y: 50, width: 44, height: 18 }

const paddleAt = (middle: number): Rect => ({
  x: middle - PADDLE_WIDTH / 2,
  y: PADDLE_Y,
  width: PADDLE_WIDTH,
  height: PADDLE_HEIGHT,
})

const wallBrick = (row: number, col: number): Brick => ({
  row,
  x: WALL_LEFT + col * (BRICK_WIDTH + BRICK_GAP),
  y: WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP),
  width: BRICK_WIDTH,
  height: BRICK_HEIGHT,
})

/** The steps in the order to take them. Each needs only the ones before it. */
export const steps: Step<Game>[] = [
  {
    name: 'paddleX',
    file: 'step01-paddleX.ts',
    goal: 'Keep the whole paddle on the field, as close as it gets to where the player points.',
    hint: 'Math.max(a, b) gives the bigger of two numbers, so Math.max(target, 36) is never less than 36. Math.min(a, b) gives the smaller one. Use one inside the other, and write PADDLE_WIDTH / 2 rather than 36.',
    tryIt:
      'Move the mouse over the board, drag a finger on it, or hold ← → or A D: the paddle stops at the walls, and the ball rides along on it. Launching does nothing yet.',
    checks: ({ paddleX }) => {
      const at = (target: number, width: number, expected: number, where = '') =>
        check(
          `paddleX(${target}, ${width})${where}`,
          () => paddleX(target, width),
          String(expected),
          num,
        )
      return [
        at(240, WIDTH, 240, ', in the middle'),
        at(10, WIDTH, 36, ', near the left wall'),
        at(470, WIDTH, 444, ', near the right wall'),
        at(-100, WIDTH, 36, ', left of the field'),
        at(290, 300, 264, ', on a field 300 wide'),
      ]
    },
  },
  {
    name: 'moveBall',
    file: 'step02-moveBall.ts',
    goal: 'Move the ball on by the time that went by, at its speed.',
    hint: 'In seconds, the ball goes ball.vx * seconds to the right. { ...ball, x: 5 } is a copy of ball with another x.',
    tryIt:
      'Click the board, tap it or press Space: the ball flies off! It goes through the bricks and the walls, though, and never comes back. Press New game to try again.',
    checks: ({ moveBall }) => {
      const move = (from: Ball, seconds: number, expected: Ball) =>
        check(
          `moveBall(${describeBall(from)}, ${seconds})`,
          () => moveBall(from, seconds),
          describeBall(expected),
          describeBall,
        )
      const upRight = ball(100, 200, 150, -200)
      return [
        move(upRight, 0.5, ball(175, 100, 150, -200)),
        move(upRight, 1, ball(250, 0, 150, -200)),
        move(ball(300, 50, -120, 80), 0.25, ball(270, 70, -120, 80)),
        move(upRight, 0, upRight),
        check(
          `ball after moveBall(ball, 0.5), where ball is ${describeBall(upRight)}`,
          () => {
            const before = { ...upRight }
            moveBall(before, 0.5)
            return before
          },
          describeBall(upRight),
          describeBall,
        ),
      ]
    },
  },
  {
    name: 'bounceOffWalls',
    file: 'step03-bounceOffWalls.ts',
    goal: 'Turn the ball back where it touches the left wall, the right wall or the top.',
    hint: 'Start with let vx = ball.vx and let vy = ball.vy. Then, for example, if (ball.x - BALL_RADIUS < 0) vx = Math.abs(vx). At the end, return { ...ball, vx, vy }.',
    tryIt:
      'Launch the ball: it bounces off the walls and the top, but falls straight through the paddle and out at the bottom. Press New game to try again.',
    checks: ({ bounceOffWalls }) => {
      const bounce = (from: Ball, expected: Ball, where: string) =>
        check(
          `bounceOffWalls(ball, ${WIDTH}), where the ball ${where}`,
          () => bounceOffWalls(from, WIDTH),
          describeBall(expected),
          describeBall,
          about(from),
        )
      return [
        bounce(
          ball(3, 180, -150, -200),
          ball(3, 180, 150, -200),
          'goes into the left wall',
        ),
        bounce(
          ball(477, 180, 150, 200),
          ball(477, 180, -150, 200),
          'goes into the right wall',
        ),
        bounce(
          ball(240, 4, 150, -200),
          ball(240, 4, 150, 200),
          'goes into the top',
        ),
        bounce(
          ball(3, 180, 150, -200),
          ball(3, 180, 150, -200),
          'has turned off the left wall already',
        ),
        bounce(
          ball(240, 358, 150, 200),
          ball(240, 358, 150, 200),
          'goes out at the bottom',
        ),
      ]
    },
  },
  {
    name: 'ballLost',
    file: 'step04-ballLost.ts',
    goal: 'Find out whether all of the ball has dropped out of the bottom of the field.',
    hint: 'The ball is lost when its top edge, ball.y - BALL_RADIUS, is more than height. A comparison such as a > b is already true or false, so you can return it.',
    tryIt:
      'Let the ball fall past the paddle: you lose a life, and a new ball waits on the paddle. Lose all three and the game is over.',
    checks: ({ ballLost }) => {
      const lost = (from: Ball, height: number, expected: boolean, where: string) =>
        check(
          `ballLost(ball, ${height}), where the ball ${where}`,
          () => ballLost(from, height),
          String(expected),
          String,
          about(from),
        )
      return [
        lost(ball(240, 180, 0, 300), HEIGHT, false, 'is in the middle'),
        lost(ball(240, 362, 0, 300), HEIGHT, false, 'is halfway out'),
        lost(ball(240, 367, 0, 300), HEIGHT, true, 'is just out'),
        lost(ball(240, 500, 0, 300), HEIGHT, true, 'is far below'),
        lost(ball(100, 310, 0, 300), 300, true, 'is below a field 300 high'),
      ]
    },
  },
  {
    name: 'overlaps',
    file: 'step05-overlaps.ts',
    goal: 'Find out whether the ball touches a rectangle, such as the paddle or a brick.',
    hint: '&& means “and”. The ball touches the rectangle when ball.x + BALL_RADIUS > rect.x && ball.x - BALL_RADIUS < rect.x + rect.width, and the same for y and height.',
    tryIt:
      'Catch the ball with the paddle: it bounces back up. Wherever it lands, it goes on the same way, though, so you can’t aim it. It still flies through the bricks.',
    checks: ({ overlaps }) => {
      const touch = (from: Ball, expected: boolean, where: string) =>
        check(
          `overlaps(ball, brick), where the ball ${where}`,
          () => overlaps(from, brick),
          String(expected),
          String,
          about(from, [['brick', brick]]),
        )
      return [
        touch(ball(122, 59, 0, 0), true, 'is on the brick'),
        touch(ball(122, 72, 0, 0), true, 'touches it from below'),
        touch(ball(122, 75, 0, 0), false, 'is just below it'),
        touch(ball(96, 59, 0, 0), true, 'touches it from the left'),
        touch(ball(151, 59, 0, 0), false, 'is just right of it'),
      ]
    },
  },
  {
    name: 'bounceOffPaddle',
    file: 'step06-bounceOffPaddle.ts',
    goal: 'Send the ball up off the paddle, at an angle set by where it lands.',
    hint: 'const offset = (ball.x - middle) / (paddle.width / 2) is -1 at the left end and 1 at the right end. Then follow the plan in the file: the angle, the speed, and Math.sin and Math.cos.',
    tryIt:
      'Catch the ball near an end of the paddle: it goes off to that side. In the middle, it goes straight up. Aim at the bricks! The ball still flies through them.',
    checks: ({ bounceOffPaddle }) => {
      const middle = paddleAt(240)
      const bounce = (from: Ball, paddle: Rect, expected: Ball, where: string) =>
        check(
          `bounceOffPaddle(ball, paddle), where the ball ${where}`,
          () => bounceOffPaddle(from, paddle),
          describeBall(expected),
          describeBall,
          landing(from, paddle),
        )
      const sin60 = 300 * Math.sin(Math.PI / 3)
      return [
        bounce(
          ball(240, 325, 180, 240),
          middle,
          ball(240, 325, 0, -300),
          'lands in the middle',
        ),
        bounce(
          ball(276, 325, 180, 240),
          middle,
          ball(276, 325, sin60, -150),
          'lands on the right end',
        ),
        bounce(
          ball(222, 325, -180, 240),
          middle,
          ball(222, 325, -150, -sin60),
          'lands halfway to the left end',
        ),
        bounce(
          ball(74, 325, 0, 300),
          paddleAt(56),
          ball(74, 325, 150, -sin60),
          'lands halfway to the right end of a paddle near the left wall',
        ),
        bounce(
          ball(240, 300, 180, 240),
          middle,
          ball(240, 300, 180, 240),
          'is above the paddle',
        ),
      ]
    },
  },
  {
    name: 'hitBrick',
    file: 'step07-hitBrick.ts',
    goal: 'Find the first brick in the list that the ball touches.',
    hint: 'Go through the list with for (let i = 0; i < bricks.length; i++), and return i as soon as overlaps(ball, bricks[i]) is true. After the loop, return -1. bricks.findIndex(…) does the same in one line.',
    tryIt:
      'Hit the bricks: they break! The ball ploughs on through the wall, though, and the score stays 0.',
    checks: ({ hitBrick }) => {
      const bricks = [wallBrick(0, 0), wallBrick(0, 1), wallBrick(1, 1)]
      const list = bricks
        .map((each, index) => `${index}: ${describeBrick(each)}`)
        .join('\n')
      const hit = (from: Ball, expected: number, where: string) =>
        check(
          `hitBrick(ball, bricks), where the ball ${where}`,
          () => hitBrick(from, bricks),
          String(expected),
          String,
          [...(about(from) ?? []), { label: 'bricks', text: list }],
        )
      return [
        hit(ball(240, 300, 0, -300), -1, 'is far below the bricks'),
        hit(ball(72, 85, 0, -300), 2, 'touches brick 2 from below'),
        hit(ball(24, 63, 0, -300), 0, 'touches brick 0 from below'),
        hit(ball(72, 60, 0, -300), 1, 'touches bricks 1 and 2'),
        check(
          'hitBrick(ball, []), where no bricks are left',
          () => hitBrick(ball(72, 60, 0, -300), []),
          '-1',
        ),
      ]
    },
  },
  {
    name: 'bounceOffBrick',
    file: 'step08-bounceOffBrick.ts',
    goal: 'Send the ball back out of the side of the brick it came in through.',
    hint: 'const least = Math.min(fromLeft, fromRight, fromTop, fromBottom). Then if (least === fromLeft) return { ...ball, vx: -Math.abs(ball.vx) }, and the same for the other sides.',
    tryIt:
      'Hit a brick: it breaks, and the ball bounces back. Can you get the ball above the wall? The score still stays 0.',
    checks: ({ bounceOffBrick }) => {
      const bounce = (from: Ball, expected: Ball, where: string) =>
        check(
          `bounceOffBrick(ball, brick), where the ball ${where}`,
          () => bounceOffBrick(from, brick),
          describeBall(expected),
          describeBall,
          about(from, [['brick', brick]]),
        )
      return [
        bounce(
          ball(120, 73, 100, -200),
          ball(120, 73, 100, 200),
          'came in from below',
        ),
        bounce(
          ball(120, 45, -100, 200),
          ball(120, 45, -100, -200),
          'came in from above',
        ),
        bounce(
          ball(95, 59, 150, -100),
          ball(95, 59, -150, -100),
          'came in from the left',
        ),
        bounce(
          ball(149, 59, -150, 100),
          ball(149, 59, 150, 100),
          'came in from the right',
        ),
        bounce(
          ball(97, 72, 100, -200),
          ball(97, 72, 100, 200),
          'hit the bottom left corner, a little more from below',
        ),
      ]
    },
  },
  {
    name: 'brickPoints',
    file: 'step09-brickPoints.ts',
    goal: 'Give more points for bricks higher up: 50 in the top row, 10 in the bottom one.',
    hint: 'Count the rows from the bottom: BRICK_ROWS - row is 5 for the top row and 1 for the bottom one. Then multiply by 10.',
    tryIt:
      'Break some bricks: each red brick in the top row is worth 50 points. That top row is still the only one, though.',
    checks: ({ brickPoints }) =>
      [
        [0, 50],
        [1, 40],
        [2, 30],
        [BRICK_ROWS - 1, 10],
      ].map(([row, points]) =>
        check(`brickPoints(${row})`, () => brickPoints(row), String(points)),
      ),
  },
  {
    name: 'buildWall',
    file: 'step10-buildWall.ts',
    goal: 'Build the whole wall: five rows of ten bricks.',
    hint: 'Put a for loop over the rows around the loop over the columns: for (let row = 0; row < BRICK_ROWS; row++) { … }. Inside, y is WALL_TOP + row * (BRICK_HEIGHT + BRICK_GAP).',
    tryIt:
      'Press New game: the whole wall stands there, five rows of bricks. Lower bricks are worth less, down to 10 for purple. Clear them all to reach level 2!',
    checks: ({ buildWall }) => {
      const expectedRows = Array.from(
        { length: BRICK_ROWS },
        (_, row) => wallBrick(row, 0),
      )
      return [
        check(
          'buildWall().length',
          () => buildWall().length,
          String(BRICK_ROWS * BRICK_COLS),
        ),
        check(
          'buildWall()[0], the first brick',
          () => buildWall()[0],
          describeBrick(wallBrick(0, 0)),
          describeBrick,
        ),
        check(
          `buildWall()[${BRICK_COLS}], the first brick of the second row`,
          () => buildWall()[BRICK_COLS],
          describeBrick(wallBrick(1, 0)),
          describeBrick,
        ),
        check(
          `buildWall()[${BRICK_ROWS * BRICK_COLS - 1}], the last brick`,
          () => buildWall()[BRICK_ROWS * BRICK_COLS - 1],
          describeBrick(wallBrick(BRICK_ROWS - 1, BRICK_COLS - 1)),
          describeBrick,
        ),
        check(
          'the rows of buildWall()',
          () => buildWall(),
          expectedRows
            .map(({ row, y }) => `row ${row}: ${BRICK_COLS} bricks, y ${y}`)
            .join('\n'),
          describeRows,
        ),
      ]
    },
  },
  {
    name: 'speedFor',
    file: 'step11-speedFor.ts',
    goal: 'Make the ball faster on each level.',
    hint: '240 + level * 30 is the speed. Math.min(a, b) gives the smaller of two numbers, so Math.min(speed, 450) is never more than 450.',
    tryIt:
      'Clear the wall: on level 2 the ball is faster, and faster again on each level after it. How far can you get?',
    checks: ({ speedFor }) =>
      [
        [1, 270],
        [2, 300],
        [3, 330],
        [7, 450],
        [20, 450],
      ].map(([level, speed]) =>
        check(`speedFor(${level})`, () => speedFor(level), String(speed), num),
      ),
  },
]
