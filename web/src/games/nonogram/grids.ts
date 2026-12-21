import type { Grid, Line, Mark } from './types.ts'

const MARKS: Record<string, Mark> = {
  '#': 'filled',
  x: 'crossed',
  '.': 'empty',
}
const SYMBOLS: Record<string, string> = {
  filled: '#',
  crossed: 'x',
  empty: '.',
}

/** What the symbols in a drawing mean. */
export const KEY = '# filled  . empty\nx crossed out'

/**
 * Reads a grid from a drawing that looks like the screen: one line of text
 * per row, top row first, with `#` for a filled square, `x` for a crossed out
 * one and `.` for an empty one. Spaces don't matter.
 */
export function gridFrom(drawing: string): Grid {
  return drawing
    .trim()
    .split('\n')
    .map((text) =>
      [...text.replace(/\s/g, '')].map((symbol) => MARKS[symbol] ?? 'empty'),
    )
}

/** One line of squares from a drawing such as `# # . x`. */
export function lineFrom(drawing: string): Line {
  return gridFrom(drawing)[0]
}

/** Draws a line the way `lineFrom` reads it, with ? for what isn't a mark. */
export function drawLine(line: Line): string {
  return line.map((mark) => SYMBOLS[mark] ?? '?').join(' ')
}

/** Draws a grid the way `gridFrom` reads it. */
export function draw(grid: Grid): string {
  return grid.map(drawLine).join('\n')
}
