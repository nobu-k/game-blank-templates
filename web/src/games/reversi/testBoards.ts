import type { Board, Cell, Square } from './types.ts'

const SQUARES: Record<string, Square> = { Y: 'yellow', P: 'purple' }
const CHARS: Record<string, string> = { yellow: 'Y', purple: 'P' }

/**
 * Builds a board from a drawing that looks like the screen: the top row
 * first, `Y` for a yellow disc, `P` for a purple one and `.` for an empty
 * square.
 */
export function boardFrom(drawing: string): Board {
  return drawing
    .trim()
    .split('\n')
    .map((line) =>
      line
        .trim()
        .split(/\s+/)
        .map((char) => SQUARES[char] ?? null),
    )
}

/** Some cells, drawn on the board with one character instead of their disc. */
export type Marks = readonly (readonly [char: string, cells: readonly Cell[]])[]

function markAt(marks: Marks, col: number, row: number): string | undefined {
  const found = marks.find(([, cells]) =>
    cells.some((cell) => cell?.col === col && cell?.row === row),
  )
  return found?.[0]
}

/**
 * Draws a board the way `boardFrom` reads it, one row per line. Copes with
 * anything, since it also draws what learners' functions return.
 */
export function draw(board: Board, marks: Marks = []): string {
  if (!Array.isArray(board)) return String(board)
  if (board.length === 0) return 'an empty list'
  return board
    .map((squares: unknown, row) => {
      if (!Array.isArray(squares)) return String(squares)
      return squares
        .map((square: unknown, col) => {
          const mark = markAt(marks, col, row)
          if (mark) return mark
          if (square === null || square === undefined) return '.'
          return CHARS[String(square)] ?? String(square)
        })
        .join(' ')
    })
    .join('\n')
}
