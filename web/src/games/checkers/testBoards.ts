import type { Board, Cell, Move, Square } from './types.ts'

const SQUARES: Record<string, Square> = {
  y: { player: 'yellow', isKing: false },
  Y: { player: 'yellow', isKing: true },
  b: { player: 'blue', isKing: false },
  B: { player: 'blue', isKing: true },
}

/**
 * Builds a board from a drawing that looks like the screen: the top row
 * first, `y` for a yellow piece, `b` for a blue one, capitals for kings, and
 * `.` for an empty square.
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

/** Some cells, drawn on the board with one character instead of their piece. */
export type Marks = readonly (readonly [char: string, cells: readonly Cell[]])[]

function markAt(marks: Marks, col: number, row: number): string | undefined {
  const found = marks.find(([, cells]) =>
    cells.some((cell) => cell?.col === col && cell?.row === row),
  )
  return found?.[0]
}

/** The character for what a square holds: ? for anything but a piece. */
function charFor(square: unknown): string {
  if (square === null) return '.'
  if (typeof square !== 'object') return '?'
  const { player, isKing } = square as Record<string, unknown>
  const char = player === 'yellow' ? 'y' : player === 'blue' ? 'b' : '?'
  return isKing === true ? char.toUpperCase() : char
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
      return Array.from(squares, (square: unknown, col) => {
        return markAt(marks, col, row) ?? charFor(square)
      }).join(' ')
    })
    .join('\n')
}

/** A copy of a board, with new rows, so a test can't spoil the original. */
export function copyBoard(board: Board): Square[][] {
  return board.map((squares) => [...squares])
}

/** The cells the moves come from, go to and take, for drawing with marks. */
export function moveMarks(moves: readonly Move[]): Marks {
  const all = (pick: (move: Move) => Cell | null | undefined) =>
    moves
      .map((move) => (move ? pick(move) : null))
      .filter((cell) => cell != null)
  return [
    ['+', all((move) => move.from)],
    ['*', all((move) => move.to)],
    ['x', all((move) => move.captured)],
  ]
}
