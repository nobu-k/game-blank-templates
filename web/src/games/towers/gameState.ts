/** Puts the functions in game.ts together into a game that can be played. */
import { canMove, isSolved, move, solve, startPegs, topDisc } from './game.ts'
import { WATCH_SECONDS } from './types.ts'
import type { BestMoves, GameState, Move, Pegs, Size, Watch } from './types.ts'

export type GameAction =
  /**
   * A click, tap or key on a peg: lifts its top disc, or drops the lifted
   * disc on it. The peg of the lifted disc puts it back.
   */
  | { type: 'pick'; peg: number }
  /** A disc dragged off peg `from` and let go over peg `to`. */
  | { type: 'drop'; from: number; to: number }
  /** Puts the lifted disc back. */
  | { type: 'letGo' }
  | { type: 'restart' }
  | { type: 'new'; size: Size }
  /** Starts again from the beginning, and lets the solver play. */
  | { type: 'watch' }
  | { type: 'togglePause' }
  | { type: 'pause' }
  | { type: 'tick'; seconds: number }

/** When a watched disc comes down, as a share of the time for its move. */
export const DROP_AT = 0.4

export function startGame(size: Size, best: BestMoves, round = 0): GameState {
  return {
    size,
    pegs: startPegs(size),
    lifted: null,
    moves: 0,
    best,
    isRecord: false,
    last: null,
    watch: null,
    round,
  }
}

/** Whether `value` is a move from one of the three pegs to another. */
export function isMove(value: unknown): value is Move {
  if (typeof value !== 'object' || value === null) return false
  const { from, to } = value as Record<string, unknown>
  const pegs: unknown[] = [0, 1, 2]
  return pegs.includes(from) && pegs.includes(to)
}

const samePegs = (a: Pegs, b: Pegs) => JSON.stringify(a) === JSON.stringify(b)

/** Three pegs to draw, whatever the functions in game.ts made of them. */
export function threePegs(pegs: Pegs): Pegs {
  return [0, 1, 2].map((peg) => (Array.isArray(pegs?.[peg]) ? pegs[peg] : []))
}

/** Whether the tower is across, and nothing more is going to move. */
export function isOver(state: GameState): boolean {
  const isPlaying = state.watch !== null && state.watch.ending === null
  return !isPlaying && isSolved(state.pegs, state.size)
}

function tryMove(
  state: GameState,
  from: number,
  to: number,
  isDragged: boolean,
): GameState {
  const { pegs, size, best } = state
  if (!canMove(pegs, from, to)) {
    return {
      ...state,
      // A clicked disc stays up, to try another peg. A dragged one falls back.
      lifted: isDragged ? null : from,
      last: { type: 'refused', move: { from, to } },
    }
  }
  const disc = topDisc(pegs[from])
  const next = move(pegs, from, to)
  if (samePegs(next, pegs)) {
    return { ...state, lifted: null, last: { type: 'putBack', peg: from } }
  }
  const moves = state.moves + 1
  const isRecord =
    state.watch === null &&
    isSolved(next, size) &&
    moves < (best[size] ?? Infinity)
  return {
    ...state,
    pegs: next,
    lifted: null,
    moves,
    best: isRecord ? { ...best, [size]: moves } : best,
    isRecord,
    last: { type: 'moved', move: { from, to }, disc, isDragged },
  }
}

/** A fresh start, on which Watch plays `plan`: the solver's list of moves. */
export function startWatch(state: GameState, plan: unknown): GameState {
  const moves: Move[] = Array.isArray(plan) ? plan : []
  const fresh = startGame(state.size, state.best, state.round + 1)
  return {
    ...fresh,
    watch: {
      plan: moves,
      done: 0,
      seconds: 0,
      isPaused: false,
      ending: moves.length === 0 ? 'unsolved' : null,
    },
  }
}

/**
 * Watch, `seconds` later. Each move takes WATCH_SECONDS: a rest, then the
 * disc goes up, and at DROP_AT of the time it comes down on its new peg.
 */
export function advanceWatch(state: GameState, seconds: number): GameState {
  const { watch } = state
  if (!watch || watch.isPaused || watch.ending !== null) return state
  const period = WATCH_SECONDS[state.size]
  let next = state
  let time = watch.seconds + seconds
  let done = watch.done
  let ending: Watch['ending'] = null
  // A frame lasts at most 0.1 s, so only one or two things happen in one.
  for (let turn = 0; turn < 4 && ending === null; turn++) {
    const planned = watch.plan[done]
    if (next.lifted === null) {
      if (time < period) break
      time -= period
      if (!isMove(planned) || !canMove(next.pegs, planned.from, planned.to)) {
        ending = 'refused'
      } else {
        next = {
          ...next,
          lifted: planned.from,
          last: { type: 'lifted', peg: planned.from },
        }
      }
    } else {
      if (time < period * DROP_AT) break
      next = { ...tryMove(next, planned.from, planned.to, false), lifted: null }
      done += 1
      if (done >= watch.plan.length) {
        ending = isSolved(next.pegs, next.size) ? 'solved' : 'unsolved'
      }
    }
  }
  return { ...next, watch: { ...watch, done, seconds: time, ending } }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const { pegs, lifted, watch } = state

  switch (action.type) {
    case 'pick': {
      if (watch) {
        return watch.ending === null
          ? state
          : { ...state, last: { type: 'busy' } }
      }
      if (isSolved(pegs, state.size)) return state
      const { peg } = action
      if (lifted === null) {
        return topDisc(pegs[peg]) === 0
          ? { ...state, last: { type: 'empty', peg } }
          : { ...state, lifted: peg, last: { type: 'lifted', peg } }
      }
      if (peg === lifted) {
        return { ...state, lifted: null, last: { type: 'putBack', peg } }
      }
      return tryMove(state, lifted, peg, false)
    }

    case 'drop': {
      const { from, to } = action
      if (watch || isSolved(pegs, state.size)) return state
      if (from === to) {
        return { ...state, lifted: null, last: { type: 'putBack', peg: from } }
      }
      return tryMove(state, from, to, true)
    }

    case 'letGo':
      if (watch || lifted === null) return state
      return { ...state, lifted: null, last: { type: 'putBack', peg: lifted } }

    case 'restart':
      return startGame(state.size, state.best, state.round + 1)

    case 'new':
      return startGame(action.size, state.best, state.round + 1)

    case 'watch':
      return startWatch(state, solve(state.size, 0, 2))

    case 'togglePause':
    case 'pause': {
      if (!watch || watch.ending !== null) return state
      const isPaused = action.type === 'pause' || !watch.isPaused
      if (isPaused === watch.isPaused) return state
      return { ...state, watch: { ...watch, isPaused } }
    }

    case 'tick':
      return advanceWatch(state, action.seconds)
  }
}
