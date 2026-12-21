/** Puts the functions in game.ts together into a game that can be played. */
import {
  candidates,
  colOf,
  isSolved,
  peers,
  rowOf,
  setValue,
  singleCandidate,
  solve,
  toggleMark,
} from './game.ts'
import { gridFrom } from './grids.ts'
import { PUZZLES } from './puzzles.ts'
import type {
  BestTimes,
  GameState,
  Level,
  Marks,
  Position,
} from './types.ts'

export type GameAction =
  | { type: 'select'; position: Position }
  | { type: 'move'; rows: number; cols: number }
  /** Writes or pencils in a digit in the selected cell. A 0 erases it. */
  | { type: 'enter'; digit: number; now: number }
  | { type: 'pencil' }
  | { type: 'fillMarks' }
  | { type: 'hint'; now: number }
  | { type: 'giveUp'; now: number }
  | { type: 'new'; level: Level; number: number; now: number }

export const cellAt = ({ row, col }: Position): number => row * 9 + col

export const positionOf = (cell: number): Position => ({
  row: rowOf(cell),
  col: colOf(cell),
})

/** A random puzzle of the level, other than the one played last. */
export function pickPuzzle(
  level: Level,
  last: number | null = null,
  random: () => number = Math.random,
): number {
  const numbers = PUZZLES[level].map((_, number) => number)
  const choices = numbers.filter((number) => number !== last)
  return choices[Math.floor(random() * choices.length)]
}

export function startGame(
  level: Level,
  number: number,
  best: BestTimes,
  now: number,
): GameState {
  const [givens, solution] = PUZZLES[level][number]
  return {
    level,
    number,
    givens: gridFrom(givens),
    solution: gridFrom(solution),
    grid: gridFrom(givens),
    marks: Array.from({ length: 81 }, () => []),
    selected: null,
    pencil: false,
    hints: 0,
    startedAt: now,
    endedAt: null,
    shown: null,
    best,
    isRecord: false,
    notice: null,
  }
}

/** Whole seconds from the start of the game until it ended, or until `now`. */
export function secondsTaken(state: GameState, now: number): number {
  return Math.max(0, Math.floor(((state.endedAt ?? now) - state.startedAt) / 1000))
}

/** Whole seconds as minutes and seconds, such as 4:05. */
export function formatTime(seconds: number): string {
  const minutes = Math.floor(seconds / 60)
  return `${minutes}:${String(seconds % 60).padStart(2, '0')}`
}

function withMarks(all: readonly Marks[], cell: number, marks: Marks): Marks[] {
  return all.map((each, other) => (other === cell ? marks : each))
}

/**
 * The state with `digit` in `cell`. The same digit goes from the pencil
 * marks of the cell's peers, and a solved grid ends the game.
 */
function place(state: GameState, cell: number, digit: number, now: number): GameState {
  const grid = setValue(state.grid, cell, digit)
  const around = new Set(peers(cell))
  const marks = state.marks.map((each, other) =>
    digit !== 0 && around.has(other) && each.includes(digit)
      ? each.filter((mark) => mark !== digit)
      : each,
  )
  const next = { ...state, grid, marks, notice: null }
  if (!isSolved(grid)) return next

  const seconds = secondsTaken(state, now)
  const best = state.best[state.level]
  const isRecord = state.hints === 0 && (best === null || seconds < best)
  return {
    ...next,
    endedAt: now,
    isRecord,
    best: isRecord ? { ...state.best, [state.level]: seconds } : state.best,
  }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const isOver = state.endedAt !== null

  switch (action.type) {
    case 'select':
      return { ...state, selected: action.position, notice: null }

    case 'move': {
      const clamp = (value: number) => Math.max(0, Math.min(8, value))
      const from = state.selected
      const selected = from
        ? { row: clamp(from.row + action.rows), col: clamp(from.col + action.cols) }
        : { row: 0, col: 0 }
      return { ...state, selected, notice: null }
    }

    case 'enter': {
      if (isOver || !state.selected) return state
      const cell = cellAt(state.selected)
      const { digit } = action
      if (state.givens[cell] !== 0) return { ...state, notice: { type: 'given' } }
      if (digit === 0 && state.grid[cell] === 0) {
        return { ...state, marks: withMarks(state.marks, cell, []), notice: null }
      }
      if (digit !== 0 && state.pencil) {
        if (state.grid[cell] !== 0) return { ...state, notice: { type: 'filled' } }
        const marks = toggleMark(state.marks[cell], digit)
        return { ...state, marks: withMarks(state.marks, cell, marks), notice: null }
      }
      return place(state, cell, digit, action.now)
    }

    case 'pencil':
      return { ...state, pencil: !state.pencil, notice: null }

    case 'fillMarks': {
      if (isOver) return state
      const marks = state.grid.map((digit, cell) =>
        digit === 0 ? candidates(state.grid, cell) : state.marks[cell],
      )
      return { ...state, marks, notice: null }
    }

    case 'hint': {
      if (isOver) return state
      // A wrong digit would lead the hint astray, so point that out first.
      const wrong = state.grid.findIndex(
        (digit, cell) => digit !== 0 && digit !== state.solution[cell],
      )
      if (wrong !== -1) {
        return {
          ...state,
          hints: state.hints + 1,
          selected: positionOf(wrong),
          notice: { type: 'wrong', cell: wrong },
        }
      }
      const single = singleCandidate(state.grid)
      if (!single) return { ...state, notice: { type: 'stuck' } }
      const { cell, digit } = single
      const next = place({ ...state, hints: state.hints + 1 }, cell, digit, action.now)
      return { ...next, selected: positionOf(cell), notice: { type: 'hint', cell, digit } }
    }

    case 'giveUp': {
      if (isOver) return state
      const shown = solve(state.givens)
      if (!shown) return { ...state, notice: { type: 'noSolution' } }
      return { ...state, shown, endedAt: action.now, notice: null }
    }

    case 'new':
      return startGame(action.level, action.number, state.best, action.now)
  }
}
