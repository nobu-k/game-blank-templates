import { SIZE } from './types.ts'
import type { Board, Cell } from './types.ts'

/**
 * The holes of the board, worked out here rather than with game.ts, which a
 * learner may not have finished.
 */
function isHole(col: number, row: number): boolean {
  return (col >= 2 && col <= 4) || (row >= 2 && row <= 4)
}

/**
 * Builds a board from a drawing that looks like the screen: the top row comes
 * first, `o` is a peg and `.` an empty hole, two characters per column.
 * The corners stay blank. The drawing may be indented.
 */
export function boardFrom(drawing: string): Board {
  const lines = drawing.split('\n').filter((line) => line.trim() !== '')
  const indent = Math.min(...lines.map((line) => line.search(/\S/)))
  return Array.from({ length: SIZE }, (_, row) =>
    Array.from(
      { length: SIZE },
      (_, col) => lines[row]?.[indent + col * 2] === 'o' && isHole(col, row),
    ),
  )
}

/** Draws a board the way `boardFrom` reads it, with `x` on `marked` cells. */
export function draw(board: Board, marked: readonly Cell[] = []): string {
  return board
    .map((pegs, row) =>
      pegs
        .map((peg, col) => {
          if (marked.some((cell) => cell.col === col && cell.row === row)) {
            return 'x'
          }
          if (!isHole(col, row)) return ' '
          return peg ? 'o' : '.'
        })
        .join(' ')
        .trimEnd(),
    )
    .join('\n')
}

/** `draw` with the column numbers above and the row numbers beside it. */
export function drawWithNumbers(board: Board): string {
  const top = `   ${board[0].map((_, col) => col).join(' ')}`
  const rows = draw(board)
    .split('\n')
    .map((line, row) => `${row}  ${line}`.trimEnd())
  return [top, ...rows].join('\n')
}
