/** Puts the functions in game.ts together into a game that can be played. */
import {
  cellAt,
  columnOf,
  isSolved,
  nextMark,
  paintLine,
  randomPicture,
  rowOf,
  runsOf,
} from './game.ts'
import { PICTURES } from './pictures.ts'
import { randomFrom } from './random.ts'
import { solveByLines } from './solver.ts'
import { PICTURE_COLORS } from './types.ts'
import type {
  BestTimes,
  Cell,
  Clues,
  GameState,
  Grid,
  Kind,
  Mark,
  Size,
  Tool,
} from './types.ts'

export type GameAction =
  /** A button or finger goes down on a square: a stroke begins. */
  | { type: 'press'; cell: Cell; tool: Tool; now: number }
  /** The stroke reaches another square. */
  | { type: 'drag'; cell: Cell }
  /** The button or finger comes up: the stroke is done. */
  | { type: 'release'; now: number }
  | { type: 'undo' }
  | { type: 'clear' }
  | { type: 'new'; size: Size; kind: Kind; seed: number }

/** How many random pictures to try for one that needs no guessing. */
const RANDOM_TRIES = 40

/** The clock stops at 99:59. */
export const MAX_SECONDS = 99 * 60 + 59

/** The numbers beside the rows and above the columns of a picture. */
export function cluesFor(picture: Grid): Clues {
  const indexes = picture.map((_, index) => index)
  return {
    rows: indexes.map((row) => runsOf(rowOf(picture, row))),
    columns: indexes.map((col) => runsOf(columnOf(picture, col))),
  }
}

export function emptyGrid(size: number): Grid {
  return Array.from({ length: size }, () => Array<Mark>(size).fill('empty'))
}

/** The grid with `mark` on each of `cells` that holds `was`. */
export function paint(
  grid: Grid,
  cells: readonly Cell[],
  was: Mark,
  mark: Mark,
): Grid {
  const keys = new Set(cells.map(({ col, row }) => `${col},${row}`))
  return grid.map((line, row) =>
    line.map((each, col) =>
      each === was && keys.has(`${col},${row}`) ? mark : each,
    ),
  )
}

/** What a tool makes of a mark. Crossing out a cross takes it away. */
export function markFor(tool: Tool, mark: Mark): Mark {
  if (tool === 'fill') return nextMark(mark)
  return mark === 'crossed' ? 'empty' : 'crossed'
}

const isSameCell = (a: Cell, b: Cell) => a.col === b.col && a.row === b.row

const isSameGrid = (a: Grid, b: Grid) =>
  a.length === b.length &&
  a.every((line, row) => line.every((mark, col) => mark === b[row]?.[col]))

/** Whole seconds from `start` to `end`, both in ms, as the clock shows them. */
export function secondsBetween(start: number | null, end: number): number {
  if (start === null) return 0
  return Math.min(MAX_SECONDS, Math.max(0, Math.floor((end - start) / 1000)))
}

/** Whole seconds as minutes and seconds, such as 1:05. */
export function formatTime(seconds: number): string {
  const minutes = Math.floor(seconds / 60)
  return `${minutes}:${String(seconds % 60).padStart(2, '0')}`
}

/** A random picture of the size, other than the one played last. */
export function pickPicture(
  size: Size,
  last: number | null,
  random: () => number,
): number {
  const numbers = PICTURES[size].map((_, number) => number)
  const choices = numbers.filter((number) => number !== last)
  return choices[Math.floor(random() * choices.length)]
}

/**
 * A random picture whose clues lead to it without guessing. After
 * RANDOM_TRIES pictures that all need guessing, the last one will do: any
 * grid that fits the clues counts as solved.
 */
export function randomPuzzle(size: number, random: () => number): Grid {
  let picture = randomPicture(size, random)
  for (let tries = 1; tries < RANDOM_TRIES; tries++) {
    if (solveByLines(cluesFor(picture), size)) break
    picture = randomPicture(size, random)
  }
  return picture
}

/**
 * A new puzzle of the given size and kind, picked with the seed's random
 * numbers. `last` is the picture to skip, so New game never repeats it.
 */
export function startGame(
  size: Size,
  kind: Kind,
  seed: number,
  best: BestTimes,
  last: number | null = null,
): GameState {
  const random = randomFrom(seed)
  const fresh = {
    size,
    kind,
    grid: emptyGrid(size),
    past: [],
    stroke: null,
    startedAt: null,
    endedAt: null,
    best,
    isRecord: false,
  }
  if (kind === 'picture') {
    const number = pickPicture(size, last, random)
    const { name, color, grid } = PICTURES[size][number]
    return { ...fresh, number, name, color, clues: cluesFor(grid) }
  }
  const picture = randomPuzzle(size, random)
  const color = PICTURE_COLORS[Math.floor(random() * PICTURE_COLORS.length)]
  return { ...fresh, number: null, name: null, color, clues: cluesFor(picture) }
}

/** The state with its stroke done, ready for Undo if it changed anything. */
function endStroke(state: GameState): GameState {
  const { stroke } = state
  if (!stroke) return state
  const past = isSameGrid(state.grid, stroke.before)
    ? state.past
    : [...state.past, stroke.before]
  return { ...state, stroke: null, past }
}

export function gameReducer(state: GameState, action: GameAction): GameState {
  const isOver = state.endedAt !== null

  switch (action.type) {
    case 'press': {
      if (isOver) return state
      const { cell, tool, now } = action
      // A second finger ends the first one's stroke.
      const ended = endStroke(state)
      const { grid } = ended
      const was = cellAt(grid, cell)
      const mark = markFor(tool, was)
      return {
        ...ended,
        grid: paint(grid, paintLine(cell, cell), was, mark),
        stroke: { from: cell, to: cell, was, mark, before: grid },
        startedAt: state.startedAt ?? now,
      }
    }

    case 'drag': {
      const { stroke } = state
      if (isOver || !stroke || isSameCell(stroke.to, action.cell)) return state
      const { from, was, mark, before } = stroke
      return {
        ...state,
        grid: paint(before, paintLine(from, action.cell), was, mark),
        stroke: { ...stroke, to: action.cell },
      }
    }

    case 'release': {
      if (isOver || !state.stroke) return state
      const next = endStroke(state)
      if (next.past === state.past || !isSolved(next.grid, next.clues)) {
        return next
      }
      const seconds = secondsBetween(next.startedAt, action.now)
      const previous = state.best[state.size]
      const isRecord = previous === undefined || seconds < previous
      return {
        ...next,
        endedAt: action.now,
        isRecord,
        best: isRecord ? { ...state.best, [state.size]: seconds } : state.best,
      }
    }

    case 'undo': {
      const previous = state.past.at(-1)
      if (isOver || state.stroke || !previous) return state
      return { ...state, grid: previous, past: state.past.slice(0, -1) }
    }

    case 'clear': {
      const grid = emptyGrid(state.size)
      if (isOver || state.stroke || isSameGrid(state.grid, grid)) return state
      return { ...state, grid, past: [...state.past, state.grid] }
    }

    case 'new': {
      const isSame = action.size === state.size && action.kind === state.kind
      const last = isSame ? state.number : null
      return startGame(action.size, action.kind, action.seed, state.best, last)
    }
  }
}
