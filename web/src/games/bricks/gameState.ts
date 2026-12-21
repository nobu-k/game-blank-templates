/** Puts the functions in game.ts together into a game that can be played. */
import {
  ballLost,
  bounceOffBrick,
  bounceOffPaddle,
  bounceOffWalls,
  brickPoints,
  buildWall,
  hitBrick,
  moveBall,
  paddleX,
  speedFor,
} from './game.ts'
import {
  BALL_RADIUS,
  HEIGHT,
  LIVES,
  PADDLE_HEIGHT,
  PADDLE_SPEED,
  PADDLE_WIDTH,
  PADDLE_Y,
  WIDTH,
} from './types.ts'
import type { Ball, GameState, Rect, Steer } from './types.ts'

/** How far from straight up a launched ball goes: 30 degrees. */
export const LAUNCH_ANGLE = Math.PI / 6

/**
 * The ball moves this many seconds at a time, which at its top speed is less
 * than a unit, so it can't jump over a brick or the paddle in a long frame.
 */
const SUB_STEP = 1 / 480

/** A longer frame counts as this many seconds, as after a pause in the page. */
const MAX_SECONDS = 0.1

/** How many broken bricks the page keeps, to show them bursting. */
const MAX_BROKEN = 6

export type GameAction =
  /** Time passes. */
  | { type: 'tick'; seconds: number }
  /** The player points at `x` with the mouse or a finger. */
  | { type: 'aim'; x: number }
  /** The keys held down push the paddle this way, from now on. */
  | { type: 'steer'; steer: Steer }
  | { type: 'launch' }
  /** Launches a waiting ball, pauses a moving one, or goes on after a pause. */
  | { type: 'togglePause' }
  /** Pauses a moving ball and lets go of the keys, for when the page goes out of sight. */
  | { type: 'pause' }
  | { type: 'new' }

/** The paddle, with its middle at `paddle`. */
export function paddleRect(paddle: number): Rect {
  return {
    x: paddle - PADDLE_WIDTH / 2,
    y: PADDLE_Y,
    width: PADDLE_WIDTH,
    height: PADDLE_HEIGHT,
  }
}

/** A ball that sits still on top of the paddle. */
export function restingBall(paddle: number): Ball {
  return { x: paddle, y: PADDLE_Y - BALL_RADIUS, vx: 0, vy: 0 }
}

/** Which way a ball launched from `paddle` goes: toward the middle, 1 right and -1 left. */
export function launchSide(paddle: number): 1 | -1 {
  return paddle <= WIDTH / 2 ? 1 : -1
}

export function startGame(best: number): GameState {
  const paddle = WIDTH / 2
  return {
    ball: restingBall(paddle),
    paddle,
    steer: 0,
    bricks: buildWall(),
    broken: [],
    hits: 0,
    lives: LIVES,
    level: 1,
    score: 0,
    best,
    status: 'serve',
    serve: 'start',
    isRecord: false,
  }
}

/** Sends a waiting ball up, at the speed of the level. */
export function launch(state: GameState): GameState {
  if (state.status !== 'serve') return state
  const speed = speedFor(state.level)
  const ball: Ball = {
    ...state.ball,
    vx: launchSide(state.paddle) * speed * Math.sin(LAUNCH_ANGLE),
    vy: -speed * Math.cos(LAUNCH_ANGLE),
  }
  return { ...state, ball, status: 'playing' }
}

/** Moves the paddle as close to `target` as it goes. A waiting ball comes along. */
function movePaddle(state: GameState, target: number): GameState {
  const paddle = paddleX(target, WIDTH)
  if (paddle === state.paddle) return state
  const ball = state.status === 'serve' ? restingBall(paddle) : state.ball
  return { ...state, paddle, ball }
}

/** The paddle goes where the player points, unless the game stands still. */
export function aim(state: GameState, x: number): GameState {
  if (state.status !== 'serve' && state.status !== 'playing') return state
  return movePaddle(state, x)
}

function endGame(state: GameState): GameState {
  const isRecord = state.score > state.best
  return {
    ...state,
    status: 'over',
    isRecord,
    best: isRecord ? state.score : state.best,
  }
}

/**
 * The game `seconds` later. The keys move the paddle, and the ball moves in
 * small steps, bouncing and breaking bricks on the way.
 */
export function advance(state: GameState, seconds: number): GameState {
  if (state.status !== 'serve' && state.status !== 'playing') return state
  const time = Math.min(seconds, MAX_SECONDS)
  const steered =
    state.steer === 0
      ? state
      : movePaddle(state, state.paddle + state.steer * PADDLE_SPEED * time)
  if (steered.status !== 'playing' || !(time > 0)) return steered

  const paddle = paddleRect(steered.paddle)
  let { ball, bricks, broken, hits, score } = steered
  const count = Math.ceil(time / SUB_STEP)
  for (let i = 0; i < count; i++) {
    ball = moveBall(ball, time / count)
    ball = bounceOffWalls(ball, WIDTH)
    ball = bounceOffPaddle(ball, paddle)

    const brick = bricks[hitBrick(ball, bricks)]
    if (brick) {
      ball = bounceOffBrick(ball, brick)
      bricks = bricks.filter((each) => each !== brick)
      broken = [...broken.slice(1 - MAX_BROKEN), brick]
      hits += 1
      score += brickPoints(brick.row)
      if (bricks.length === 0) {
        return {
          ...steered,
          ball: restingBall(steered.paddle),
          bricks: buildWall(),
          broken,
          hits,
          score,
          level: steered.level + 1,
          status: 'serve',
          serve: 'cleared',
        }
      }
    }

    if (ballLost(ball, HEIGHT)) {
      const lost = { ...steered, ball, bricks, broken, hits, score }
      if (steered.lives <= 1) return endGame({ ...lost, lives: 0 })
      return {
        ...lost,
        ball: restingBall(steered.paddle),
        lives: steered.lives - 1,
        status: 'serve',
        serve: 'missed',
      }
    }
  }
  return { ...steered, ball, bricks, broken, hits, score }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'tick':
      return advance(state, action.seconds)

    case 'aim':
      return aim(state, action.x)

    case 'steer':
      return action.steer === state.steer
        ? state
        : { ...state, steer: action.steer }

    case 'launch':
      return launch(state)

    case 'togglePause':
      if (state.status === 'serve') return launch(state)
      if (state.status === 'playing') return { ...state, status: 'paused' }
      if (state.status === 'paused') return { ...state, status: 'playing' }
      return state

    case 'pause':
      if (state.status === 'playing') {
        return { ...state, status: 'paused', steer: 0 }
      }
      return state.steer === 0 ? state : { ...state, steer: 0 }

    case 'new':
      return startGame(state.best)
  }
}
