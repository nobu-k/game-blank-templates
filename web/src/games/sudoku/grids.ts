import type { Grid } from './types.ts'

/**
 * Reads a grid from text: 81 digits and dots (for empty cells) row by row,
 * from the top left. Spaces, line breaks and the lines of a drawing such as
 * `draw` makes are skipped.
 */
export function gridFrom(text: string): Grid {
  return [...text.replace(/[^.0-9]/g, '')].map((char) =>
    char === '.' ? 0 : Number(char),
  )
}

/**
 * Draws a grid with lines between the boxes, and a dot for an empty cell.
 * `show` picks what to write in each cell instead of its digit.
 */
export function draw(
  grid: Grid,
  show: (digit: number, cell: number) => string = (digit) =>
    digit === 0 ? '.' : String(digit),
): string {
  const rows: string[] = []
  for (let row = 0; row < 9; row++) {
    if (row === 3 || row === 6) rows.push('------+-------+------')
    const cells = Array.from({ length: 9 }, (_, col) =>
      show(grid[row * 9 + col] ?? 0, row * 9 + col),
    )
    rows.push(
      [cells.slice(0, 3), cells.slice(3, 6), cells.slice(6)]
        .map((box) => box.join(' '))
        .join(' | '),
    )
  }
  return rows.join('\n')
}
