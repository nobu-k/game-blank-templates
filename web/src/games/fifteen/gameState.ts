/** Puts the functions in game.ts together into a game that can be played. */
import { isSolved, shuffle, slideLine } from './game.ts'
import { SHUFFLE_MOVES } from './types.ts'
import type { BestMoves, GameState, Size, Tiles } from './types.ts'

export type GameAction =
  | { type: 'slide'; index: number; now: number }
  | { type: 'restart' }
  | { type: 'new'; size: Size; tiles: Tiles }

/** The solved puzzle: 1, 2, 3 and so on, with the gap last. */
export function solvedTiles(size: Size): Tiles {
  const count = size * size
  return Array.from({ length: count }, (_, index) => (index + 1) % count)
}

export function createTiles(
  size: Size,
  random: () => number = Math.random,
): Tiles {
  const solved = solvedTiles(size)
  let tiles = shuffle(solved, SHUFFLE_MOVES[size], size, random)
  // Random slides can end up back at the start. Try again, but only a few
  // times, so that an unfinished shuffle in learning mode can't hang the page.
  for (let tries = 1; tries < 5 && isSolved(tiles); tries++) {
    tiles = shuffle(solved, SHUFFLE_MOVES[size], size, random)
  }
  return tiles
}

/** How many tiles slid from `before` to `after`: every changed place but the gap's. */
export function countMoves(before: Tiles, after: Tiles): number {
  const changed = before.filter((tile, index) => after[index] !== tile).length
  return Math.max(0, changed - 1)
}

export function startGame(size: Size, tiles: Tiles, best: BestMoves): GameState {
  return {
    size,
    start: tiles,
    tiles,
    previous: null,
    moves: 0,
    startedAt: null,
    solvedAt: null,
    startedSolved: isSolved(tiles),
    best,
    isRecord: false,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'slide': {
      if (state.solvedAt !== null) return state
      const tiles = slideLine(state.tiles, action.index, state.size)
      const moved = countMoves(state.tiles, tiles)
      if (moved === 0) return state

      const moves = state.moves + moved
      const next: GameState = {
        ...state,
        tiles,
        previous: state.tiles,
        moves,
        startedAt: state.startedAt ?? action.now,
      }
      if (!isSolved(tiles)) return next

      const best = state.best[state.size]
      const isRecord = !state.startedSolved && (best === null || moves < best)
      return {
        ...next,
        solvedAt: action.now,
        isRecord,
        best: isRecord ? { ...state.best, [state.size]: moves } : state.best,
      }
    }

    case 'restart':
      return startGame(state.size, state.start, state.best)

    case 'new':
      return startGame(action.size, action.tiles, state.best)
  }
}
