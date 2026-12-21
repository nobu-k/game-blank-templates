import type { Board } from './types.ts'

/**
 * Builds a board from a drawing that looks like the screen, such as
 * `X O . / . X . / . . O`: the top row first, `.` for an empty square.
 * Spaces, slashes and line breaks are left out.
 */
export function boardFrom(drawing: string): Board {
  return [...drawing.replace(/[\s/]/g, '')].map((square) =>
    square === 'X' || square === 'O' ? square : null,
  )
}

/** Draws a board the way `boardFrom` reads it, one row per line. */
export function draw(board: Board): string {
  if (!Array.isArray(board)) return String(board)
  const rows: string[] = []
  for (let start = 0; start < board.length; start += 3) {
    const row = board.slice(start, start + 3) as unknown[]
    const squares = row.map((square) =>
      square === null || square === undefined ? '.' : String(square),
    )
    rows.push(squares.join(' '))
  }
  return rows.join('\n') || 'an empty list'
}
