import type { Board, Direction, Row } from './types.ts'

export const DIRECTIONS_FOR_TESTS: readonly Direction[] = ['left', 'right', 'up', 'down']

/**
 * Builds a board from a drawing that looks like the screen: the top row
 * first, and `.` for an empty square.
 */
export function boardFrom(drawing: string): Board {
  return drawing
    .trim()
    .split('\n')
    .map((line) =>
      line
        .trim()
        .split(/\s+/)
        .map((each) => (each === '.' ? 0 : Number(each))),
    )
}

/** Draws a board the way `boardFrom` reads it, with the numbers lined up. */
export function draw(board: Board): string {
  if (!Array.isArray(board) || !board.every(Array.isArray)) {
    return describeValue(board)
  }
  const texts = board.map((row) =>
    row.map((value) => (value === 0 ? '.' : String(value))),
  )
  const width = Math.max(1, ...texts.flat().map((text) => text.length))
  return texts
    .map((row) => row.map((text) => text.padStart(width)).join(' '))
    .join('\n')
}

/** A row as it looks in code, such as [2, 4, 0, 0]. */
export function describeRow(row: Row): string {
  return Array.isArray(row) ? `[${row.join(', ')}]` : describeValue(row)
}

/** Anything a learner's function might return, in words. */
export function describeValue(value: unknown): string {
  if (value === undefined) return 'undefined'
  try {
    return JSON.stringify(value) ?? String(value)
  } catch {
    return String(value)
  }
}
