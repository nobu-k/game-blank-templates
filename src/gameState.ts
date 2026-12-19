/** Puts the functions in game.ts together into a game that can be played. */
import {
  closeGaps,
  groupAt,
  groupScore,
  hasMoves,
  isRemovable,
  randomColor,
  removeFromColumn,
  undo,
} from './game.ts'
import { CLEAR_BONUS, COLS, ROWS } from './types.ts'
import type {
  BestScores,
  Board,
  Cell,
  ColorCount,
  GameState,
  Tile,
} from './types.ts'

export type GameAction =
  | { type: 'remove'; cell: Cell }
  | { type: 'undo' }
  | { type: 'restart' }
  | { type: 'new'; colors: ColorCount; board: Board }

export function createBoard(colors: ColorCount): Board {
  return Array.from({ length: COLS }, (_, col) =>
    Array.from({ length: ROWS }, (_, row) => ({
      id: col * ROWS + row,
      color: randomColor(colors),
    })),
  )
}

export function removeTiles(board: Board, tiles: readonly Tile[]): Board {
  return closeGaps(board.map((column) => removeFromColumn(column, tiles)))
}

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

    case 'undo':
      return undo(state)

    case 'restart':
      return { ...state, past: [], present: past[0] ?? present }

    case 'new':
      return startGame(action.colors, action.board, best)
  }
}
