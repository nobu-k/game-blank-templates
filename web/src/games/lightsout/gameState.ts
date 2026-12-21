/** Puts the functions in game.ts together into a game that can be played. */
import {
  chaseHint,
  isSolved,
  neighborsOf,
  press,
  randomPuzzle,
} from './game.ts'
import { PUZZLE_PRESSES } from './types.ts'
import type {
  BestPresses,
  Board,
  Cell,
  GameState,
  Hint,
  Size,
} from './types.ts'

export type GameAction =
  | { type: 'press'; cell: Cell }
  | { type: 'hint' }
  | { type: 'restart' }
  | { type: 'new'; size: Size; board: Board }

export function sameCell(a: Cell, b: Cell): boolean {
  return a.col === b.col && a.row === b.row
}

export function isOnBoard(board: Board, { col, row }: Cell): boolean {
  const width = board[row]?.length ?? 0
  return row >= 0 && col >= 0 && col < width
}

/** The lights a press on `cell` switches: that one and its neighbors. */
export function cellsSwitchedBy(board: Board, cell: Cell): Cell[] {
  return [cell, ...neighborsOf(cell)].filter((each) => isOnBoard(board, each))
}

export function pressAll(board: Board, cells: readonly Cell[]): Board {
  return cells.reduce(press, board)
}

/** A new puzzle with at least one light on. */
export function createPuzzle(
  size: Size,
  random: () => number = Math.random,
): Board {
  let board = randomPuzzle(size, PUZZLE_PRESSES[size], random)
  // Random presses can cancel each other out. A few tries are plenty.
  for (let tries = 1; tries < 10 && isSolved(board); tries++) {
    board = randomPuzzle(size, PUZZLE_PRESSES[size], random)
  }
  return board
}

/**
 * Once only the bottom row is lit, chasing can't move the lights any further.
 * This tries every choice of lights to press in the top row, and returns the
 * smallest one after which one more chasing pass switches every light off.
 */
function topRowPresses(board: Board): Cell[] {
  const width = board[0]?.length ?? 0
  const topRow = Array.from({ length: width }, (_, col) => ({ col, row: 0 }))
  const choices = Array.from({ length: 2 ** width }, (_, bits) =>
    topRow.filter(({ col }) => bits & (1 << col)),
  ).sort((a, b) => a.length - b.length)
  const works = (presses: Cell[]) => {
    const next = pressAll(board, presses)
    return isSolved(pressAll(next, chaseHint(next)))
  }
  return choices.find((presses) => presses.length > 0 && works(presses)) ?? []
}

/** What the Hint button marks: the next chasing pass, or top-row presses. */
export function hintFor(board: Board): Hint {
  if (isSolved(board)) return { cells: [], isTopRow: false }
  const pass = chaseHint(board)
  if (pass.length > 0) return { cells: pass, isTopRow: false }
  return { cells: topRowPresses(board), isTopRow: true }
}

export function startGame(
  size: Size,
  board: Board,
  best: BestPresses,
): GameState {
  return {
    size,
    best,
    start: board,
    board,
    presses: 0,
    hint: null,
    isRecord: false,
  }
}

/**
 * The hint after pressing `cell`. The order of presses doesn't matter, so
 * pressing a marked light keeps the other marks. Any other press ends the hint.
 */
function hintAfter(hint: Hint | null, cell: Cell): Hint | null {
  if (!hint?.cells.some((each) => sameCell(each, cell))) return null
  const cells = hint.cells.filter((each) => !sameCell(each, cell))
  return cells.length > 0 ? { ...hint, cells } : null
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case 'press': {
      const { size, best, board } = state
      if (isSolved(board) || !isOnBoard(board, action.cell)) return state

      const next = press(board, action.cell)
      const presses = state.presses + 1
      const isRecord = isSolved(next) && presses < (best[size] ?? Infinity)
      return {
        ...state,
        best: isRecord ? { ...best, [size]: presses } : best,
        board: next,
        presses,
        hint: hintAfter(state.hint, action.cell),
        isRecord,
      }
    }

    case 'hint':
      return { ...state, hint: hintFor(state.board) }

    case 'restart':
      return startGame(state.size, state.start, state.best)

    case 'new':
      return startGame(action.size, action.board, state.best)
  }
}
