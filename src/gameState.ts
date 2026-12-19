import {
  CLEAR_BONUS,
  groupAt,
  groupScore,
  hasMoves,
  isRemovable,
  removeTiles,
} from './game.ts'
import type { Board, Cell, ColorCount } from './game.ts'

export type BestScores = Readonly<Record<ColorCount, number>>

export interface Turn {
  readonly board: Board
  readonly score: number
  /** Whether this turn ended the game with a new best score. */
  readonly isRecord: boolean
}

export interface GameState {
  readonly colors: ColorCount
  readonly best: BestScores
  readonly past: readonly Turn[]
  readonly present: Turn
}

export type GameAction =
  | { type: 'remove'; cell: Cell }
  | { type: 'undo' }
  | { type: 'restart' }
  | { type: 'new'; colors: ColorCount; board: Board }

export function startGame(
  colors: ColorCount,
  board: Board,
  best: BestScores,
): GameState {
  return {
    colors,
    best,
    past: [],
    present: { board, score: 0, isRecord: false },
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const { colors, best, past, present } = state

  switch (action.type) {
    case 'remove': {
      const group = groupAt(present.board, action.cell)
      if (!isRemovable(group)) return state

      const board = removeTiles(present.board, group)
      const bonus = board.length === 0 ? CLEAR_BONUS : 0
      const score = present.score + groupScore(group.length) + bonus
      const isRecord = !hasMoves(board) && score > best[colors]
      return {
        colors,
        best: isRecord ? { ...best, [colors]: score } : best,
        past: [...past, present],
        present: { board, score, isRecord },
      }
    }

    case 'undo': {
      const previous = past.at(-1)
      if (!previous) return state
      return { ...state, past: past.slice(0, -1), present: previous }
    }

    case 'restart':
      return { ...state, past: [], present: past[0] ?? present }

    case 'new':
      return startGame(action.colors, action.board, best)
  }
}
