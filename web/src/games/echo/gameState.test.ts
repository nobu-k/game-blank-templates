import { describe, expect, it } from 'vitest'
import {
  advance,
  gameReducer,
  isMoving,
  light,
  newGame,
  playbackSeconds,
  press,
  startGame,
} from './gameState.ts'
import { FLASH_SECONDS, ROUND_PAUSE, START_PAUSE } from './types.ts'
import type { GameState, Pad } from './types.ts'

/** A game showing `sequence`, at the start of its playback. */
function showing(sequence: Pad[], changes: Partial<GameState> = {}): GameState {
  return { ...startGame(0), sequence, status: 'showing', clock: 0, ...changes }
}

/** A game waiting for the player to repeat `sequence`. */
function repeating(
  sequence: Pad[],
  changes: Partial<GameState> = {},
): GameState {
  return showing(sequence, { status: 'repeating', ...changes })
}

/** Advances in small steps, as the screen would, for `seconds`. */
function wait(state: GameState, seconds: number): GameState {
  for (let left = seconds; left > 1e-9; left -= 0.01) {
    state = advance(state, Math.min(0.01, left))
  }
  return state
}

/** The pads that light up during the playback, in order. */
function watch(state: GameState): Pad[] {
  const seen: Pad[] = []
  let lastKey: string | undefined
  while (state.status === 'showing') {
    const lit = light(state)
    if (lit && lit.key !== lastKey) seen.push(lit.pad)
    lastKey = lit?.key
    state = advance(state, 0.01)
  }
  return seen
}

describe('newGame', () => {
  it('starts with one random pad, after a short pause', () => {
    const state = newGame({ ...startGame(6), game: 2 }, () => 0.6)
    expect(state.sequence).toEqual([2])
    expect(state.status).toBe('showing')
    expect(state.clock).toBe(-START_PAUSE)
    expect(state.best).toBe(6)
    expect(state.game).toBe(3)
    expect(light(state)).toBeNull()
  })
})

describe('the playback', () => {
  it('lights every pad in turn, the same one twice too', () => {
    expect(watch(showing([2, 0, 0, 3]))).toEqual([2, 0, 0, 3])
  })

  it('ends with the player’s turn', () => {
    const state = showing([1, 2])
    const almost = advance(state, playbackSeconds(state) - 0.01)
    expect(almost.status).toBe('showing')
    const done = advance(almost, 0.02)
    expect(done.status).toBe('repeating')
    expect(done.presses).toEqual([])
  })

  it('gets faster each round', () => {
    expect(playbackSeconds(showing([0, 1, 2]))).toBeCloseTo(3 / 2.5)
    expect(playbackSeconds(showing(Array(20).fill(0)))).toBeCloseTo(20 / 4)
  })

  it('keeps time only when something moves', () => {
    expect(isMoving(showing([0]))).toBe(true)
    const waiting = repeating([0])
    expect(isMoving(waiting)).toBe(false)
    expect(advance(waiting, 1)).toBe(waiting)
    expect(isMoving({ ...waiting, status: 'over' })).toBe(false)
  })
})

describe('press', () => {
  it('only plays the pad before the game starts', () => {
    const state = press(startGame(0), 3)
    expect(state.status).toBe('ready')
    expect(state.presses).toEqual([])
    expect(light(state)?.pad).toBe(3)
    expect(isMoving(state)).toBe(true)
    const later = wait(state, FLASH_SECONDS + 0.05)
    expect(light(later)).toBeNull()
    expect(isMoving(later)).toBe(false)
  })

  it('does nothing during the playback', () => {
    const state = showing([0, 1])
    expect(press(state, 0)).toBe(state)
  })

  it('counts right presses', () => {
    const state = press(repeating([2, 1, 3]), 2)
    expect(state.status).toBe('repeating')
    expect(state.presses).toEqual([2])
    expect(light(state)?.pad).toBe(2)
  })

  it('lights each of two quick presses of one pad anew', () => {
    const first = press(repeating([1, 1, 3]), 1)
    const second = press(advance(first, 0.05), 1)
    expect(light(second)?.pad).toBe(1)
    expect(light(second)?.key).not.toBe(light(first)?.key)
  })

  it('starts the next round, one pad longer, after the last pad', () => {
    let state = repeating([2, 1], { score: 1 })
    state = press(press(state, 2), 1, () => 0.99)
    expect(state.status).toBe('showing')
    expect(state.score).toBe(2)
    expect(state.sequence).toEqual([2, 1, 3])
    expect(state.clock).toBe(-ROUND_PAUSE)
    expect(watch(state)).toEqual([1, 2, 1, 3])
  })

  it('ends the game at a wrong pad, and keeps the best score', () => {
    const lose = (score: number) =>
      press(repeating([2, 1, 0, 3], { score, best: 5, presses: [2] }), 3)
    const low = lose(3)
    expect(low.status).toBe('over')
    expect(low.presses).toEqual([2, 3])
    expect([low.best, low.isRecord]).toEqual([5, false])
    expect(light(low)).toBeNull()
    expect([lose(7).best, lose(7).isRecord]).toEqual([7, true])
  })
})

describe('gameReducer', () => {
  it('pauses, and plays the sequence again when it goes on', () => {
    const state = repeating([0, 1, 2], { presses: [0, 1] })
    const paused = gameReducer(state, { type: 'togglePause' })
    expect(paused.status).toBe('paused')
    expect(isMoving(paused)).toBe(false)
    const resumed = gameReducer(paused, { type: 'togglePause' })
    expect(resumed.status).toBe('showing')
    expect(resumed.presses).toEqual([])
    expect(resumed.clock).toBe(-START_PAUSE)
  })

  it('pauses only the playback when the page goes out of sight', () => {
    expect(gameReducer(showing([0]), { type: 'pause' }).status).toBe('paused')
    const state = repeating([0])
    expect(gameReducer(state, { type: 'pause' })).toBe(state)
  })

  it('starts a new game and keeps the best score', () => {
    const over = repeating([0, 1], { status: 'over', score: 4, best: 9 })
    const next = gameReducer(over, { type: 'start', random: 0.3 })
    expect(next.status).toBe('showing')
    expect(next.sequence).toEqual([1])
    expect(next.score).toBe(0)
    expect(next.best).toBe(9)
  })

  it('plays a whole game through', () => {
    let state = gameReducer(startGame(2), { type: 'start', random: 0 })
    for (let round = 1; round <= 5; round++) {
      state = wait(state, 10)
      expect(state.status).toBe('repeating')
      for (const pad of state.sequence) {
        state = gameReducer(state, { type: 'press', pad, random: 0.5 })
      }
      expect(state.score).toBe(round)
    }
    state = wait(state, 10)
    state = gameReducer(state, { type: 'press', pad: 3, random: 0 })
    expect(state.status).toBe('over')
    expect(state.best).toBe(5)
    expect(state.isRecord).toBe(true)
  })
})
