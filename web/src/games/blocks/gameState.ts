/** Puts the functions in game.ts together into a game that can be played. */
import {
  cellsOf,
  clearRows,
  dropDistance,
  fits,
  fullRows,
  lockPiece,
  movePiece,
  nextFromBag,
  rotate,
  scoreFor,
  speedFor,
  wallKick,
} from './game.ts'
import {
  BLOCKS,
  BOX_SIZES,
  CLEAR_SECONDS,
  COLS,
  LOCK_SECONDS,
  ROWS,
  ROWS_PER_LEVEL,
} from './types.ts'
import type { GameState, Piece, Shape, Well } from './types.ts'

export type GameAction =
  /** Time passes. `random`, from 0 up to 1, picks the shape of a new piece. */
  | { type: 'tick'; seconds: number; random: number }
  /** One column to the left (-1) or to the right (1). */
  | { type: 'move'; dx: number }
  | { type: 'rotate' }
  /** One row down, or locks a piece that lies on something. */
  | { type: 'softDrop'; random: number }
  /** All the way down, and locks. */
  | { type: 'hardDrop'; random: number }
  /** Pauses a game in play, and starts or resumes one that stands still. */
  | { type: 'togglePause' }
  /** Pauses a game in play, for when the page goes out of sight. */
  | { type: 'pause' }
  /** Two numbers from 0 up to 1, for the first two shapes. */
  | { type: 'new'; random: readonly [number, number] }

export function emptyWell(): Well {
  return Array.from({ length: ROWS }, () => Array(COLS).fill(null))
}

/** The level, which starts at 1 and goes up every ten rows cleared. */
export function levelFor(lines: number): number {
  return 1 + Math.floor(lines / ROWS_PER_LEVEL)
}

/** A new piece of `shape`, at the top of the well in the middle. */
export function spawn(shape: Shape): Piece {
  const col = Math.floor((COLS - BOX_SIZES[shape]) / 2)
  return { shape, blocks: BLOCKS[shape], col, row: 0 }
}

export function startGame(
  best: number,
  random: () => number = Math.random,
): GameState {
  const first = nextFromBag([], random)
  const second = nextFromBag(first.bag, random)
  return {
    well: emptyWell(),
    piece: spawn(first.shape),
    next: second.shape,
    bag: second.bag,
    clearing: [],
    score: 0,
    lines: 0,
    best,
    status: 'ready',
    wait: 0,
    isRecord: false,
  }
}

/** Seconds a piece takes to fall one row at the current level. */
export function fallSeconds(state: GameState): number {
  return 1 / speedFor(levelFor(state.lines))
}

/** Where the piece lands if it drops straight down. */
export function landing(well: Well, piece: Piece): Piece {
  return movePiece(piece, 0, dropDistance(well, piece))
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

/** The next piece comes in at the top. If it doesn't fit, the game is over. */
function spawnNext(
  state: GameState,
  well: Well,
  random: () => number,
): GameState {
  const piece = spawn(state.next)
  const { shape: next, bag } = nextFromBag(state.bag, random)
  const spawned = { ...state, well, piece, next, bag, clearing: [], wait: 0 }
  return fits(well, cellsOf(piece)) ? spawned : endGame(spawned)
}

/** Puts the piece in the well. Rows it fills start to flash, and score. */
function lock(
  state: GameState,
  piece: Piece,
  random: () => number,
): GameState {
  const well = lockPiece(state.well, piece)
  // Only rows the piece landed in can have just become full.
  const landed = cellsOf(piece).map((cell) => cell.row)
  const rows = fullRows(well).filter((row) => landed.includes(row))
  if (rows.length === 0) return spawnNext(state, well, random)

  const level = levelFor(state.lines)
  const lines = state.lines + rows.length
  const points = scoreFor(rows.length, level)
  const reached = levelFor(lines)
  return {
    ...state,
    well,
    piece: undefined,
    clearing: rows,
    wait: 0,
    score: state.score + points,
    lines,
    lastClear: {
      lines: rows.length,
      points,
      level: reached > level ? reached : undefined,
    },
  }
}

/**
 * The game `seconds` later. The piece falls at most one row per call, and
 * locks once it has lain on something for a moment.
 */
export function advance(
  state: GameState,
  seconds: number,
  random: () => number = Math.random,
): GameState {
  if (state.status !== 'playing') return state
  const wait = state.wait + seconds
  const { piece, well } = state

  // Full rows flash for a moment, then go, and the next piece comes.
  if (!piece) {
    if (!(wait >= CLEAR_SECONDS)) return { ...state, wait }
    return spawnNext(state, clearRows(well, state.clearing), random)
  }

  const interval = fallSeconds(state)
  const below = movePiece(piece, 0, 1)
  if (fits(well, cellsOf(below))) {
    if (!(wait >= interval)) return { ...state, wait }
    // Never more than one row behind, however long a frame took.
    const left = Math.min(wait - interval, interval)
    return { ...state, piece: below, wait: left }
  }
  if (!(wait >= Math.max(interval, LOCK_SECONDS))) return { ...state, wait }
  return lock(state, piece, random)
}

/**
 * Lets the player act on the piece. Starts a game that waits for its first
 * key; does nothing while paused, after the end, or while rows flash.
 */
function play(
  state: GameState,
  act: (state: GameState, piece: Piece) => GameState,
): GameState {
  if (state.status === 'paused' || state.status === 'over') return state
  const started: GameState =
    state.status === 'ready' ? { ...state, status: 'playing' } : state
  return started.piece ? act(started, started.piece) : started
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'tick':
      return advance(state, action.seconds, () => action.random)

    case 'move':
      return play(state, (current, piece) => {
        const moved = movePiece(piece, action.dx, 0)
        return fits(current.well, cellsOf(moved))
          ? { ...current, piece: moved }
          : current
      })

    case 'rotate':
      return play(state, (current, piece) => {
        const turned = wallKick(current.well, rotate(piece))
        return turned ? { ...current, piece: turned } : current
      })

    case 'softDrop':
      return play(state, (current, piece) => {
        const below = movePiece(piece, 0, 1)
        return fits(current.well, cellsOf(below))
          ? { ...current, piece: below, wait: 0 }
          : lock(current, piece, () => action.random)
      })

    case 'hardDrop':
      return play(state, (current, piece) =>
        lock(current, landing(current.well, piece), () => action.random),
      )

    case 'togglePause':
      if (state.status === 'playing') return { ...state, status: 'paused' }
      if (state.status === 'over') return state
      return { ...state, status: 'playing' }

    case 'pause':
      return state.status === 'playing' ? { ...state, status: 'paused' } : state

    case 'new': {
      const [first, second] = action.random
      const numbers = [first, second]
      return startGame(state.best, () => numbers.shift() ?? 0)
    }
  }
}
