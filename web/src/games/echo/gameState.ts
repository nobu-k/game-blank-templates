/** Puts the functions in game.ts together into a game that can be played. */
import {
  bestAfter,
  extendSequence,
  isCorrectSoFar,
  isRoundComplete,
  litPadAt,
  speedFor,
} from './game.ts'
import { FLASH_SECONDS, ROUND_PAUSE, START_PAUSE } from './types.ts'
import type { GameState, Pad } from './types.ts'

export type GameAction =
  /** Time passes. */
  | { type: 'tick'; seconds: number }
  /** `random`, from 0 up to 1, picks a new pad if the press ends a round. */
  | { type: 'press'; pad: Pad; random: number }
  /** Starts a new game right away. */
  | { type: 'start'; random: number }
  /** Pauses the playback or the player's turn, or goes on after a pause. */
  | { type: 'togglePause' }
  /** Pauses the playback, for when the page goes out of sight. */
  | { type: 'pause' }

/** A game that waits for Start. */
export function startGame(best: number, game = 0): GameState {
  return {
    sequence: [],
    presses: [],
    status: 'ready',
    clock: 0,
    flash: null,
    score: 0,
    best,
    isRecord: false,
    pressCount: 0,
    game,
  }
}

/** A new game, about to show its first pad. */
export function newGame(
  state: GameState,
  random: () => number = Math.random,
): GameState {
  return {
    ...startGame(state.best, state.game + 1),
    sequence: extendSequence([], random),
    status: 'showing',
    clock: -START_PAUSE,
  }
}

/** Pads a second in this round's playback. */
export function playbackSpeed(state: GameState): number {
  const speed = speedFor(state.sequence.length)
  // Anything but a number above 0 would make the playback last forever.
  return speed > 0 && Number.isFinite(speed) ? speed : 1
}

/** How long this round's playback lasts, in seconds. */
export function playbackSeconds(state: GameState): number {
  return state.sequence.length / playbackSpeed(state)
}

/**
 * The pad that is lit now, if any, with a key that changes each time a pad
 * lights up, so the page knows when to start its tone.
 */
export function light(state: GameState): { pad: Pad; key: string } | null {
  if (state.status === 'paused' || state.status === 'over') return null
  if (state.flash) {
    return { pad: state.flash.pad, key: `press ${state.pressCount}` }
  }
  if (state.status !== 'showing' || state.clock < 0) return null
  const speed = playbackSpeed(state)
  const pad = litPadAt(state.sequence, state.clock, speed)
  if (pad === null || pad === undefined) return null
  const turn = Math.floor(state.clock * speed)
  return {
    pad,
    key: `game ${state.game} round ${state.sequence.length} turn ${turn}`,
  }
}

/** Whether time changes anything now, so the clock has to keep going. */
export function isMoving(state: GameState): boolean {
  if (state.status === 'paused' || state.status === 'over') return false
  return state.status === 'showing' || state.flash !== null
}

/** The pad that should have been pressed instead of the last one. */
export function expectedPad(state: GameState): Pad | undefined {
  return state.sequence[state.presses.length - 1]
}

function endGame(state: GameState): GameState {
  const best = bestAfter(state.best, state.score)
  return {
    ...state,
    status: 'over',
    flash: null,
    best,
    isRecord: best > state.best,
  }
}

/**
 * Presses `pad`. While the game waits for Start, that only plays the pad.
 * During the player's turn, a wrong pad ends the game, and the last right one
 * starts the next round, with one more pad.
 */
export function press(
  state: GameState,
  pad: Pad,
  random: () => number = Math.random,
): GameState {
  if (state.status !== 'ready' && state.status !== 'repeating') return state
  const pressed: GameState = {
    ...state,
    flash: { pad, seconds: FLASH_SECONDS },
    pressCount: state.pressCount + 1,
  }
  if (state.status === 'ready') return pressed

  const presses = [...state.presses, pad]
  if (!isCorrectSoFar(state.sequence, presses)) {
    return endGame({ ...pressed, presses })
  }
  if (!isRoundComplete(state.sequence, presses)) return { ...pressed, presses }
  return {
    ...pressed,
    presses,
    score: state.sequence.length,
    sequence: extendSequence(state.sequence, random),
    status: 'showing',
    clock: -ROUND_PAUSE,
  }
}

/** The game `seconds` later: the playback goes on, and presses fade. */
export function advance(state: GameState, seconds: number): GameState {
  if (!isMoving(state)) return state
  let next = state
  if (state.flash) {
    const left = state.flash.seconds - seconds
    next = {
      ...next,
      flash: left > 0 ? { ...state.flash, seconds: left } : null,
    }
  }
  if (state.status === 'showing') {
    const clock = state.clock + seconds
    next =
      clock >= playbackSeconds(state)
        ? { ...next, status: 'repeating', presses: [], clock: 0 }
        : { ...next, clock }
  }
  return next
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'tick':
      return advance(state, action.seconds)

    case 'press':
      return press(state, action.pad, () => action.random)

    case 'start':
      return newGame(state, () => action.random)

    case 'togglePause':
      if (state.status === 'showing' || state.status === 'repeating') {
        return pauseGame(state)
      }
      if (state.status === 'paused') return resume(state)
      return state

    case 'pause':
      return state.status === 'showing' ? pauseGame(state) : state
  }
}

function pauseGame(state: GameState): GameState {
  return { ...state, status: 'paused', flash: null }
}

/**
 * Goes on after a pause. The playback starts again from its first pad, so
 * no pad is missed, and the presses so far are forgotten.
 */
function resume(state: GameState): GameState {
  return { ...state, status: 'showing', presses: [], clock: -START_PAUSE }
}
