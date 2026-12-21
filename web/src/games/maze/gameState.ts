/** Puts the functions in game.ts together into a game that can be played. */
import {
  canStep,
  carveMaze,
  directionTo,
  isAtExit,
  isInside,
  neighbor,
  removeWall,
} from './game.ts'
import { carveWalk, closedMaze } from './mazes.ts'
import {
  CARVE_SECONDS,
  HOLD_SECONDS,
  REPEAT_SECONDS,
  SQUARES,
  START,
} from './types.ts'
import type {
  BestTimes,
  Bump,
  Carving,
  Cell,
  Direction,
  GameState,
  Maze,
  Size,
  Visited,
} from './types.ts'

export type GameAction =
  /** Time passes. */
  | { type: 'tick'; seconds: number }
  /** An arrow key goes down: one step now, and more while it stays down. */
  | { type: 'press'; direction: Direction }
  | { type: 'release'; direction: Direction }
  /** Lets go of every key, for when the page loses the focus. */
  | { type: 'releaseAll' }
  /** One step, from a swipe. */
  | { type: 'step'; direction: Direction }
  /** A click or tap on a square. */
  | { type: 'walkTo'; cell: Cell }
  /** Shows the new maze at once, without the rest of its carving. */
  | { type: 'skip' }
  | { type: 'toggleWay' }
  /** A new round. `seed` decides the maze. */
  | { type: 'new'; size: Size; seed: number; animate: boolean }

/** Random numbers from 0 up to 1 that always come out the same for a seed. */
export function seededRandom(seed: number): () => number {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

/**
 * `random` for a carving. A carving needs one number for each square, so a
 * learner's carving that keeps asking stops with an error, rather than
 * freezing the page.
 */
function forCarving(random: () => number, squares: number): () => number {
  const limit = 4 * squares * squares
  let calls = 0
  return () => {
    if (++calls > limit) {
      throw new Error(
        `carveMaze called random() more than ${limit} times for ${squares * squares} squares. Does it mark every square it carves to as visited?`,
      )
    }
    return random()
  }
}

const sameCell = (a: Cell, b: Cell) => a.col === b.col && a.row === b.row

/**
 * Whether `cell` is one of the squares of `maze`. The page checks this
 * itself, so that a step that isn't finished yet can't make it read outside
 * the maze.
 */
export function isOnMaze(maze: Maze, { col, row }: Cell): boolean {
  return maze[row]?.[col] !== undefined
}

function nothingVisited(size: number): Visited {
  return Array.from({ length: size }, () => Array<boolean>(size).fill(false))
}

/** `visited` with `cell` visited too. */
function visit(visited: Visited, { col, row }: Cell): Visited {
  if (visited[row]?.[col] !== false) return visited
  return visited.map((squares, index) =>
    index === row ? squares.map((each, c) => each || c === col) : squares,
  )
}

function startCarving(
  size: Size,
  maze: Maze,
  random: () => number,
): Carving | null {
  const walk = carveWalk(maze, random)
  if (walk.length < 2) return null
  const squares = SQUARES[size]
  return {
    walk,
    shown: 0,
    speed: (walk.length - 1) / CARVE_SECONDS[size],
    maze: closedMaze(squares),
    carved: visit(nothingVisited(squares), START),
    stack: [START],
  }
}

export function startRound(
  size: Size,
  seed: number,
  best: BestTimes,
  animate: boolean,
  round = 0,
): GameState {
  const squares = SQUARES[size]
  const random = seededRandom(seed)
  const maze = carveMaze(squares, forCarving(random, squares))
  const carving = animate ? startCarving(size, maze, random) : null
  return {
    size,
    maze,
    player: START,
    trail: visit(nothingVisited(squares), START),
    steps: 0,
    seconds: 0,
    status: carving ? 'carving' : 'ready',
    carving,
    held: [],
    holdWait: 0,
    showWay: false,
    helped: false,
    best,
    isRecord: false,
    bump: null,
    round,
  }
}

function finishCarving(state: GameState): GameState {
  if (state.status !== 'carving') return state
  return { ...state, status: 'ready', carving: null }
}

/** The carving `seconds` further on: the digger moves, and knocks down walls. */
function carve(state: GameState, seconds: number): GameState {
  const { carving } = state
  if (!carving) return finishCarving(state)
  const { walk } = carving
  const shown = Math.min(
    carving.shown + Math.max(0, seconds) * carving.speed,
    walk.length - 1,
  )
  let { maze, carved, stack } = carving
  for (let i = Math.floor(carving.shown) + 1; i <= Math.floor(shown); i++) {
    const cell = walk[i]
    if (carved[cell.row]?.[cell.col]) {
      // Back one square, to where there is more to dig.
      stack = stack.slice(0, -1)
    } else {
      maze = removeWall(maze, stack[stack.length - 1], cell)
      carved = visit(carved, cell)
      stack = [...stack, cell]
    }
  }
  if (shown >= walk.length - 1) return finishCarving(state)
  return { ...state, carving: { ...carving, shown, maze, carved, stack } }
}

function bumped(
  state: GameState,
  kind: Bump['kind'],
  direction?: Direction,
): GameState {
  const count = (state.bump?.count ?? 0) + 1
  return { ...state, bump: { kind, direction, count } }
}

function win(state: GameState): GameState {
  const squares = SQUARES[state.size]
  const seconds = Math.round(state.seconds * 10) / 10
  const best = state.best[state.size]
  // Only the real exit counts, whatever a step in learning mode says.
  const isRealExit = sameCell(state.player, {
    col: squares - 1,
    row: squares - 1,
  })
  const isRecord =
    isRealExit && !state.helped && (best === null || seconds < best)
  return {
    ...state,
    status: 'won',
    seconds,
    held: [],
    showWay: false,
    isRecord,
    best: isRecord ? { ...state.best, [state.size]: seconds } : state.best,
  }
}

/** One step in `direction`, unless a wall or the edge is in the way. */
export function move(state: GameState, direction: Direction): GameState {
  if (state.status !== 'ready' && state.status !== 'playing') return state
  const { maze, player } = state
  const squares = SQUARES[state.size]
  const next = neighbor(player, direction)
  if (sameCell(next, player)) return state
  if (!isInside(next, squares)) return bumped(state, 'edge', direction)
  if (isOnMaze(maze, player) && !canStep(maze, player, direction)) {
    return bumped(state, 'wall', direction)
  }
  const moved: GameState = {
    ...state,
    player: next,
    trail: visit(state.trail, next),
    steps: state.steps + 1,
    status: 'playing',
    bump: null,
  }
  return isAtExit(next, squares) ? win(moved) : moved
}

/** The game `seconds` later: the carving goes on, the clock runs, and a held key walks. */
export function advance(state: GameState, passed: number): GameState {
  // The first frame can come with a time a little before the last one.
  const seconds = Math.max(0, passed)
  let next = state.status === 'carving' ? carve(state, seconds) : state
  if (next.status === 'playing') {
    next = { ...next, seconds: next.seconds + seconds }
  }
  const direction = next.held.at(-1)
  if (!direction || (next.status !== 'ready' && next.status !== 'playing')) {
    return next
  }
  let wait = next.holdWait + seconds
  // A slow frame can make up for a few steps, but no more.
  for (let i = 0; i < 3 && wait >= REPEAT_SECONDS; i++) {
    wait -= REPEAT_SECONDS
    next = move(next, direction)
  }
  if (next.status === 'won') return next
  return { ...next, holdWait: Math.min(wait, REPEAT_SECONDS) }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'tick':
      return advance(state, action.seconds)

    case 'press': {
      // The first key during the carving only skips it.
      if (state.status === 'carving') return finishCarving(state)
      const moved = move(state, action.direction)
      if (moved.status !== 'ready' && moved.status !== 'playing') return moved
      const held = [
        ...state.held.filter((each) => each !== action.direction),
        action.direction,
      ]
      // The next step comes HOLD_SECONDS later, and then every REPEAT_SECONDS.
      return { ...moved, held, holdWait: REPEAT_SECONDS - HOLD_SECONDS }
    }

    case 'release': {
      if (!state.held.includes(action.direction)) return state
      const held = state.held.filter((each) => each !== action.direction)
      return { ...state, held }
    }

    case 'releaseAll':
      return state.held.length === 0 ? state : { ...state, held: [] }

    case 'step':
      if (state.status === 'carving') return finishCarving(state)
      return move(state, action.direction)

    case 'walkTo': {
      if (state.status === 'carving') return finishCarving(state)
      if (state.status !== 'ready' && state.status !== 'playing') return state
      if (sameCell(action.cell, state.player)) return state
      const direction = directionTo(state.player, action.cell)
      return direction ? move(state, direction) : bumped(state, 'far')
    }

    case 'skip':
      return finishCarving(state)

    case 'toggleWay':
      if (state.status !== 'ready' && state.status !== 'playing') return state
      return { ...state, showWay: !state.showWay, helped: true, bump: null }

    case 'new':
      return startRound(
        action.size,
        action.seed,
        state.best,
        action.animate,
        state.round + 1,
      )
  }
}
