/** Puts the functions in game.ts together into a game that can be played. */
import {
  anyJumpLeft,
  canJump,
  isOnBoard,
  jump,
  jumpsFrom,
  pegAt,
  pegsLeft,
  undo,
} from './game.ts'
import { CENTER, SIZE } from './types.ts'
import type { Board, Cell, GameState } from './types.ts'

export type GameAction =
  /**
   * A click, tap or Enter on `cell`: picks the peg there, or jumps the
   * picked peg to the hole there. Any other hole lets go of the picked peg.
   */
  | { type: 'pick'; cell: Cell }
  | { type: 'letGo' }
  | { type: 'jump'; from: Cell; to: Cell }
  | { type: 'undo' }
  | { type: 'restart' }

export function sameCell(a: Cell, b: Cell): boolean {
  return a.col === b.col && a.row === b.row
}

/** Every cell of the grid, row by row from the top, on the board or not. */
export const GRID: readonly Cell[] = Array.from(
  { length: SIZE * SIZE },
  (_, i) => ({ col: i % SIZE, row: Math.floor(i / SIZE) }),
)

/** The board at the start: a peg in every hole but the center. */
export function createBoard(): Board {
  return Array.from({ length: SIZE }, (_, row) =>
    Array.from(
      { length: SIZE },
      (_, col) => isOnBoard({ col, row }) && !sameCell({ col, row }, CENTER),
    ),
  )
}

export function startGame(best: number | null): GameState {
  return { history: [createBoard()], picked: null, best, isRecord: false }
}

export function currentBoard(state: GameState): Board {
  return state.history[state.history.length - 1]
}

function tryJump(state: GameState, from: Cell, to: Cell): GameState {
  const board = currentBoard(state)
  if (!canJump(board, from, to)) return state

  const next = jump(board, from, to)
  const isOver = !anyJumpLeft(next)
  const pegs = pegsLeft(next)
  const isRecord = isOver && (state.best === null || pegs < state.best)
  return {
    history: [...state.history, next],
    // A peg that can jump again stays picked, so it can go on.
    picked: !isOver && jumpsFrom(next, to).length > 0 ? to : null,
    best: isRecord ? pegs : state.best,
    isRecord,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const board = currentBoard(state)

  switch (action.type) {
    case 'pick': {
      const { picked } = state
      if (!anyJumpLeft(board)) return state
      if (pegAt(board, action.cell)) {
        if (picked && sameCell(picked, action.cell)) return state
        return { ...state, picked: action.cell }
      }
      if (!picked) return state
      const next = tryJump(state, picked, action.cell)
      return next === state ? { ...state, picked: null } : next
    }

    case 'letGo':
      return state.picked ? { ...state, picked: null } : state

    case 'jump':
      return tryJump(state, action.from, action.to)

    case 'undo': {
      const history = undo(state.history)
      // Never without a board, whatever undo gives back.
      if (history.length === 0 || history.length === state.history.length) {
        return state
      }
      return { ...state, history, picked: null, isRecord: false }
    }

    case 'restart':
      return {
        ...state,
        history: state.history.slice(0, 1),
        picked: null,
        isRecord: false,
      }
  }
}
