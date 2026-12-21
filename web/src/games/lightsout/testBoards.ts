import type { Board, Cell } from './types.ts'

/**
 * Builds a board from a drawing that looks like the screen: the top row comes
 * first, `#` is a light that is on and `.` one that is off.
 */
export function boardFrom(drawing: string): Board {
  return drawing
    .trim()
    .split('\n')
    .map((line) =>
      line
        .trim()
        .split(/\s+/)
        .map((light) => light === '#'),
    )
}

/** Draws a board the way `boardFrom` reads it, with `x` on the `marked` cells. */
export function draw(board: Board, marked: readonly Cell[] = []): string {
  return board
    .map((lights, row) =>
      lights
        .map((lit, col) => {
          if (marked.some((cell) => cell.col === col && cell.row === row)) {
            return 'x'
          }
          return lit ? '#' : '.'
        })
        .join(' '),
    )
    .join('\n')
}
