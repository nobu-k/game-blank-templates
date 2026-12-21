import { describe, expect, it } from 'vitest'
import { buildWall, speedFor } from './game.ts'
import {
  advance,
  aim,
  gameReducer,
  launch,
  paddleRect,
  restingBall,
  startGame,
} from './gameState.ts'
import {
  BALL_RADIUS,
  HEIGHT,
  LIVES,
  PADDLE_SPEED,
  PADDLE_WIDTH,
  PADDLE_Y,
  WIDTH,
} from './types.ts'
import type { Ball, Brick, GameState } from './types.ts'

const brick = (x: number, y: number, row = 0): Brick => ({
  row,
  x,
  y,
  width: 44,
  height: 18,
})

/** A game with the ball in flight, nothing else in the way unless asked. */
function playing(changes: Partial<GameState> = {}): GameState {
  return {
    ...startGame(0),
    bricks: [brick(2, 40)],
    status: 'playing',
    ...changes,
  }
}

/** Runs the game for `seconds`, a frame of a sixtieth at a time. */
function run(state: GameState, seconds: number): GameState {
  for (let time = 0; time < seconds; time += 1 / 60) {
    state = advance(state, 1 / 60)
  }
  return state
}

const flying = (x: number, y: number, vx: number, vy: number): Ball => ({
  x,
  y,
  vx,
  vy,
})

describe('startGame', () => {
  it('waits with the ball on the paddle, in front of a whole wall', () => {
    const state = startGame(12)
    expect(state.status).toBe('serve')
    expect(state.best).toBe(12)
    expect(state.lives).toBe(LIVES)
    expect(state.level).toBe(1)
    expect(state.bricks).toEqual(buildWall())
    expect(state.ball).toEqual(restingBall(WIDTH / 2))
    expect(state.ball.y + BALL_RADIUS).toBe(PADDLE_Y)
  })
})

describe('launch', () => {
  it('sends the ball up toward the middle, at the speed of the level', () => {
    for (const [paddle, side] of [
      [100, 1],
      [400, -1],
    ]) {
      const state = aim(startGame(0), paddle)
      const { ball, status } = launch(state)
      expect(status).toBe('playing')
      expect(Math.sign(ball.vx)).toBe(side)
      expect(ball.vy).toBeLessThan(0)
      expect(Math.hypot(ball.vx, ball.vy)).toBeCloseTo(speedFor(1))
    }
  })

  it('does nothing unless a ball waits', () => {
    const state = playing()
    expect(launch(state)).toBe(state)
  })
})

describe('aim and steer', () => {
  it('moves the paddle, and a waiting ball with it', () => {
    const state = aim(startGame(0), 100)
    expect(state.paddle).toBe(100)
    expect(state.ball).toEqual(restingBall(100))
  })

  it('keeps the paddle on the field', () => {
    expect(aim(startGame(0), -50).paddle).toBe(PADDLE_WIDTH / 2)
    expect(aim(startGame(0), WIDTH + 50).paddle).toBe(WIDTH - PADDLE_WIDTH / 2)
  })

  it('ignores the pointer while paused or over', () => {
    for (const status of ['paused', 'over'] as const) {
      const state = playing({ status })
      expect(aim(state, 100)).toBe(state)
    }
  })

  it('moves the paddle with the keys as time passes', () => {
    const state = gameReducer(startGame(0), { type: 'steer', steer: 1 })
    const moved = advance(state, 0.05)
    expect(moved.paddle).toBeCloseTo(WIDTH / 2 + PADDLE_SPEED * 0.05)
    expect(moved.ball.x).toBe(moved.paddle)
    expect(moved.status).toBe('serve')
  })
})

describe('advance', () => {
  it('does nothing while paused or over, or while a ball waits untouched', () => {
    for (const state of [
      playing({ status: 'paused' }),
      playing({ status: 'over' }),
      startGame(0),
    ]) {
      expect(advance(state, 0.05)).toBe(state)
    }
  })

  it('moves the ball and bounces it off the walls', () => {
    const state = run(playing({ ball: flying(20, 200, -300, 0) }), 0.1)
    expect(state.ball.vx).toBe(300)
    expect(state.ball.x).toBeGreaterThan(BALL_RADIUS)
  })

  it('bounces the ball off the paddle at an angle', () => {
    const paddle = 240
    const state = run(
      playing({ paddle, ball: flying(paddle + 18, 280, 0, 300) }),
      0.25,
    )
    expect(state.ball.vy).toBeLessThan(0)
    expect(state.ball.vx).toBeGreaterThan(0)
    expect(state.lives).toBe(LIVES)
  })

  it('breaks a brick, scores and bounces back', () => {
    const state = run(
      playing({
        bricks: [brick(100, 40, 0), brick(300, 40, 4)],
        ball: flying(122, 100, 0, -300),
      }),
      0.25,
    )
    expect(state.bricks).toEqual([brick(300, 40, 4)])
    expect(state.score).toBe(50)
    expect(state.hits).toBe(1)
    expect(state.broken).toEqual([brick(100, 40, 0)])
    expect(state.ball.vy).toBe(300)
  })

  it("doesn't let a fast ball through a brick in a long frame", () => {
    const state = advance(
      playing({
        bricks: [brick(100, 100), brick(300, 40)],
        ball: flying(122, 140, 0, -450),
      }),
      0.1,
    )
    expect(state.bricks).toHaveLength(1)
    expect(state.ball.vy).toBe(450)
    expect(state.ball.y).toBeGreaterThan(100 + 18)
  })

  it('takes a life for a missed ball, and puts the next on the paddle', () => {
    const state = advance(
      playing({ paddle: 60, ball: flying(400, HEIGHT, 0, 300) }),
      0.1,
    )
    expect(state.lives).toBe(LIVES - 1)
    expect(state.status).toBe('serve')
    expect(state.serve).toBe('missed')
    expect(state.ball).toEqual(restingBall(60))
  })

  it('ends the game with the last ball, and keeps the best score', () => {
    const miss = (score: number) =>
      advance(
        playing({ lives: 1, score, best: 100, ball: flying(400, HEIGHT, 0, 300) }),
        0.1,
      )
    expect(miss(40)).toMatchObject({ status: 'over', lives: 0, best: 100, isRecord: false })
    expect(miss(140)).toMatchObject({ status: 'over', best: 140, isRecord: true })
  })

  it('starts the next level, faster, when the last brick breaks', () => {
    const state = run(
      playing({
        paddle: 300,
        bricks: [brick(100, 40)],
        ball: flying(122, 100, 0, -300),
      }),
      0.25,
    )
    expect(state.level).toBe(2)
    expect(state.status).toBe('serve')
    expect(state.serve).toBe('cleared')
    expect(state.bricks).toEqual(buildWall())
    expect(state.ball).toEqual(restingBall(300))
    const { ball } = launch(state)
    expect(Math.hypot(ball.vx, ball.vy)).toBeCloseTo(speedFor(2))
    expect(speedFor(2)).toBeGreaterThan(speedFor(1))
  })

  it('can clear a whole wall in a game played by a perfect paddle', () => {
    let state = launch(startGame(0))
    for (let frame = 0; frame < 60 * 600 && state.level === 1; frame++) {
      // Keep the paddle under the ball, a little to one side to vary the angle.
      state = aim(state, state.ball.x + ((frame >> 7) % 2 ? 12 : -12))
      state = advance(state, 1 / 60)
      if (state.status === 'serve') state = launch(state)
    }
    expect(state.level).toBe(2)
    expect(state.lives).toBe(LIVES)
    expect(state.score).toBe(10 * (10 + 20 + 30 + 40 + 50))
  })
})

describe('gameReducer', () => {
  it('launches, pauses and goes on with one key', () => {
    let state = startGame(0)
    state = gameReducer(state, { type: 'togglePause' })
    expect(state.status).toBe('playing')
    state = gameReducer(state, { type: 'togglePause' })
    expect(state.status).toBe('paused')
    state = gameReducer(state, { type: 'togglePause' })
    expect(state.status).toBe('playing')
    const over = playing({ status: 'over' })
    expect(gameReducer(over, { type: 'togglePause' })).toBe(over)
  })

  it('pauses and lets go of the keys when the page is left', () => {
    const state = gameReducer(playing({ steer: -1 }), { type: 'pause' })
    expect(state.status).toBe('paused')
    expect(state.steer).toBe(0)
  })

  it('starts a new game and keeps the best score', () => {
    const over = playing({ status: 'over', score: 90, best: 300, level: 3 })
    const next = gameReducer(over, { type: 'new' })
    expect(next).toEqual(startGame(300))
  })
})

describe('paddleRect', () => {
  it('is the paddle around its middle', () => {
    expect(paddleRect(100)).toEqual({
      x: 100 - PADDLE_WIDTH / 2,
      y: PADDLE_Y,
      width: PADDLE_WIDTH,
      height: 10,
    })
  })
})
