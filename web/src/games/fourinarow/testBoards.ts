import { COLS, ROWS } from './types.ts'
import type { Board, Disc } from './types.ts'

const DISCS: Record<string, Disc> = { R: 'red', Y: 'yellow' }
const LETTERS: Record<string, string> = { red: 'R', yellow: 'Y' }

/**
 * Builds a board from a drawing that looks like the screen, such as
 * `. Y . . . . . / R R . . . . .`: the top row first, `R` for red, `Y`
 * for yellow and `.` for an empty space. Rows left out at the top are empty.
 */
export function boardFrom(drawing: string): Board {
  const rows = drawing
    .split(/[\n/]/)
    .map((line) => line.replace(/\s/g, ''))
    .filter((line) => line !== '')
    .map((line) => [...line].map((char) => DISCS[char] ?? null))
  const empty = Array.from({ length: ROWS - rows.length }, () =>
    Array<null>(COLS).fill(null),
  )
  return [...empty, ...rows]
}

/** Draws a board the way `boardFrom` reads it, one row per line. */
export function draw(board: Board): string {
  if (!Array.isArray(board)) return String(board)
  const rows = board.map((row: unknown) => {
    if (!Array.isArray(row)) return String(row)
    return row
      .map((disc: unknown) =>
        disc === null || disc === undefined
          ? '.'
          : (LETTERS[String(disc)] ?? String(disc)),
      )
      .join(' ')
  })
  return rows.join('\n') || 'an empty list'
}
