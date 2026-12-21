/** Puts the functions in game.ts together into a game that can be played. */
import { addRandomTile, canMove, highestTile, move, undo } from './game.ts'
import { SIZE, TARGET } from './types.ts'
import type { Board, Cell, Direction, GameState } from './types.ts'

export type GameAction =
  /** `seed` picks where the new tile goes, so the reducer stays pure. */
  | { type: 'move'; direction: Direction; seed: number }
  | { type: 'undo' }
  | { type: 'keepGoing' }
  | { type: 'new'; seed: number }

/** Numbers from 0 up to 1 that look random, the same ones for the same seed. */
export function seededRandom(seed: number): () => number {
  let state = Math.floor(seed * 2 ** 32) >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32
  }
}

export const EMPTY_BOARD: Board = Array.from({ length: SIZE }, () =>
  Array.from({ length: SIZE }, () => 0),
)

/** A new game's board: two tiles on random squares. */
export function createBoard(random: () => number = Math.random): Board {
  return addRandomTile(addRandomTile(EMPTY_BOARD, random), random)
}

export function startGame(board: Board, best: number, round = 0): GameState {
  return {
    best,
    bestBefore: best,
    previous: null,
    present: { board, score: 0, direction: null, added: null },
    keepGoing: false,
    blocked: null,
    undone: false,
    round,
  }
}

export function sameBoard(a: Board, b: Board): boolean {
  return (
    a.length === b.length &&
    a.every(
      (row, index) =>
        row.length === b[index]?.length &&
        row.every((value, col) => value === b[index][col]),
    )
  )
}

/** The first square that is empty in `before` and has a tile in `after`. */
export function findAdded(before: Board, after: Board): Cell | null {
  for (let row = 0; row < after.length; row++) {
    for (let col = 0; col < after[row].length; col++) {
      if (!before[row]?.[col] && after[row][col]) return { row, col }
    }
  }
  return null
}

export function isOver(state: GameState): boolean {
  return !canMove(state.present.board)
}

export function madeTarget(state: GameState): boolean {
  return highestTile(state.present.board) >= TARGET
}

/** Whether the game waits for the player to choose to keep going after the target. */
export function isWaiting(state: GameState): boolean {
  return madeTarget(state) && !state.keepGoing && !isOver(state)
}

/** Whether this game beat the best score from before it began. */
export function isRecord(state: GameState): boolean {
  return state.present.score > state.bestBefore
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'move': {
      if (isOver(state) || isWaiting(state)) return state
      const { present } = state
      const moved = move(present.board, action.direction)
      if (sameBoard(moved.board, present.board)) {
        return { ...state, blocked: { direction: action.direction, turn: present } }
      }
      const board = addRandomTile(moved.board, seededRandom(action.seed))
      const score = present.score + moved.points
      return {
        ...state,
        best: Math.max(state.best, score),
        previous: present,
        present: {
          board,
          score,
          direction: action.direction,
          added: findAdded(moved.board, board),
        },
        blocked: null,
        undone: false,
      }
    }

    case 'undo': {
      const next = undo(state)
      return next === state ? state : { ...next, undone: true }
    }

    case 'keepGoing':
      return { ...state, keepGoing: true }

    case 'new':
      return startGame(
        createBoard(seededRandom(action.seed)),
        state.best,
        state.round + 1,
      )
  }
}
