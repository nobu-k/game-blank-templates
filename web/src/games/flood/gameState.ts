/** Puts the functions in game.ts together into a game that can be played. */
import {
  bestColor,
  colorAt,
  isOneColor,
  movesLeft,
  randomBoard,
  recolor,
  region,
} from './game.ts'
import { COLORS, CORNER, MOVE_LIMITS } from './types.ts'
import type { BestMoves, Board, Cell, GameState, Size } from './types.ts'

export type GameAction =
  | { type: 'pick'; color: number }
  | { type: 'pickAt'; cell: Cell }
  | { type: 'hint' }
  | { type: 'restart' }
  | { type: 'new'; size: Size; board: Board }

export function createBoard(
  size: Size,
  random: () => number = Math.random,
): Board {
  return randomBoard(size, COLORS, random)
}

export function isOnBoard(board: Board, { col, row }: Cell): boolean {
  return (
    Number.isInteger(col) &&
    Number.isInteger(row) &&
    row >= 0 &&
    col >= 0 &&
    row < board.length &&
    col < board.length
  )
}

export function isLost({ size, board, moves }: GameState): boolean {
  return !isOneColor(board) && movesLeft(moves, MOVE_LIMITS[size]) <= 0
}

export function isOver(state: GameState): boolean {
  return isOneColor(state.board) || isLost(state)
}

export function startGame(size: Size, board: Board, best: BestMoves): GameState {
  return {
    size,
    best,
    start: board,
    board,
    moves: 0,
    hint: null,
    last: null,
    isRecord: false,
  }
}

/** Floods the region with `color`. Its own color, or any after the end, does nothing. */
function pick(state: GameState, color: number): GameState {
  const { size, best, board } = state
  const isColor = Number.isInteger(color) && color >= 0 && color < COLORS
  if (!isColor || isOver(state) || color === colorAt(board, CORNER)) {
    return state
  }

  const cells = region(board)
  const next = recolor(board, cells, color)
  const moves = state.moves + 1
  const isRecord = isOneColor(next) && moves < (best[size] ?? Infinity)
  return {
    ...state,
    best: isRecord ? { ...best, [size]: moves } : best,
    board: next,
    moves,
    hint: null,
    last: { color, gained: region(next).length - cells.length },
    isRecord,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'pick':
      return pick(state, action.color)

    case 'pickAt':
      if (!isOnBoard(state.board, action.cell)) return state
      return pick(state, colorAt(state.board, action.cell))

    case 'hint':
      if (isOver(state)) return state
      return { ...state, hint: bestColor(state.board) }

    case 'restart':
      return startGame(state.size, state.start, state.best)

    case 'new':
      return startGame(action.size, action.board, state.best)
  }
}
