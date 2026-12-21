/** Puts the functions in game.ts together into a game that can be played. */
import {
  chord,
  isWon,
  placeMines,
  revealArea,
  revealMines,
  toggleFlag,
} from './game.ts'
import { randomFrom } from './random.ts'
import { LEVELS } from './types.ts'
import type {
  BestTimes,
  Board,
  Cell,
  GameState,
  Level,
  LevelId,
} from './types.ts'

export type GameAction =
  /** A click on a square: digs a covered one, chords a revealed one. */
  | { type: 'reveal'; cell: Cell; now: number }
  | { type: 'flag'; cell: Cell }
  | { type: 'new'; level: LevelId; seed: number }

export const MAX_SECONDS = 999

export function levelOf(id: LevelId): Level {
  return LEVELS.find((level) => level.id === id) ?? LEVELS[0]
}

export function createBoard(size: number): Board {
  return Array.from({ length: size }, () =>
    Array.from({ length: size }, () => ({
      isMine: false,
      isRevealed: false,
      isFlagged: false,
    })),
  )
}

export function layMines(board: Board, mines: readonly Cell[]): Board {
  return board.map((squares, row) =>
    squares.map((square, col) =>
      mines.some((mine) => mine.col === col && mine.row === row)
        ? { ...square, isMine: true }
        : square,
    ),
  )
}

/** Whole seconds from `start` to `end` (both in ms), as the timer shows them. */
export function secondsBetween(start: number | null, end: number): number {
  if (start === null) return 0
  return Math.min(MAX_SECONDS, Math.max(0, Math.floor((end - start) / 1000)))
}

/** Whether nothing changed: the same square objects in the same places. */
function isSameBoard(a: Board, b: Board): boolean {
  return a.every((squares, row) =>
    squares.every((square, col) => square === b[row]?.[col]),
  )
}

/** The mines that have been revealed. If there are any, the game is lost. */
function revealedMines(board: Board): Cell[] {
  return board.flatMap((squares, row) =>
    squares.flatMap((square, col) =>
      square.isMine && square.isRevealed ? [{ col, row }] : [],
    ),
  )
}

/** Puts a flag on every mine, as the game does when it is won. */
export function flagMines(board: Board): Board {
  return board.map((squares) =>
    squares.map((square) =>
      square.isMine && !square.isRevealed
        ? { ...square, isFlagged: true }
        : square,
    ),
  )
}

export function startGame(
  level: LevelId,
  seed: number,
  best: BestTimes,
): GameState {
  return {
    level,
    board: createBoard(levelOf(level).size),
    phase: 'ready',
    seed,
    startedAt: null,
    endedAt: null,
    exploded: [],
    best,
    isRecord: false,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const isOver = state.phase === 'won' || state.phase === 'lost'

  switch (action.type) {
    case 'reveal': {
      const { cell, now } = action
      const square = state.board[cell.row]?.[cell.col]
      if (isOver || !square || square.isFlagged) return state

      // The mines go down only now, so the first square is never one of them.
      const level = levelOf(state.level)
      const isFirst = state.phase === 'ready'
      const before = isFirst
        ? layMines(
            state.board,
            placeMines(level.size, level.mines, cell, randomFrom(state.seed)),
          )
        : state.board
      const board = square.isRevealed
        ? chord(before, cell)
        : revealArea(before, cell)
      if (!isFirst && isSameBoard(board, before)) return state

      const startedAt = isFirst ? now : state.startedAt
      const exploded = revealedMines(board)
      if (exploded.length > 0) {
        return {
          ...state,
          board: revealMines(board),
          phase: 'lost',
          startedAt,
          endedAt: now,
          exploded,
        }
      }

      if (isWon(board)) {
        const seconds = secondsBetween(startedAt, now)
        const previous = state.best[state.level]
        const isRecord = previous === undefined || seconds < previous
        return {
          ...state,
          board: flagMines(board),
          phase: 'won',
          startedAt,
          endedAt: now,
          best: isRecord
            ? { ...state.best, [state.level]: seconds }
            : state.best,
          isRecord,
        }
      }

      return { ...state, board, phase: 'playing', startedAt }
    }

    case 'flag': {
      if (isOver) return state
      const board = toggleFlag(state.board, action.cell)
      return isSameBoard(board, state.board) ? state : { ...state, board }
    }

    case 'new':
      return startGame(action.level, action.seed, state.best)
  }
}
