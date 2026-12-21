/** Where lines are, and how the keyboard moves between them. */
import type { Box, Line, Point } from './types.ts'

/** A name for a line that is the same for equal lines, such as "across 1 0". */
export function lineKey({ dir, col, row }: Line): string {
  return `${dir} ${col} ${row}`
}

/** Whether `line` is one of the lines of a board of `size` × `size` boxes. */
export function onBoard(line: Line, size: number): boolean {
  const { dir, col, row } = line
  if (dir !== 'across' && dir !== 'down') return false
  if (!Number.isInteger(col) || !Number.isInteger(row)) return false
  const lastCol = dir === 'across' ? size - 1 : size
  const lastRow = dir === 'across' ? size : size - 1
  return col >= 0 && row >= 0 && col <= lastCol && row <= lastRow
}

/** The dots at the two ends of a line, as points. */
export function endsOf({ dir, col, row }: Line): [Point, Point] {
  const end = dir === 'across' ? { x: col + 1, y: row } : { x: col, y: row + 1 }
  return [{ x: col, y: row }, end]
}

/** Every box of a board, row by row from the top left. */
export function boxesFor(size: number): Box[] {
  return Array.from({ length: size * size }, (_, index) => ({
    col: index % size,
    row: Math.floor(index / size),
  }))
}

export type Arrow = 'ArrowLeft' | 'ArrowRight' | 'ArrowUp' | 'ArrowDown'

export function isArrow(key: string): key is Arrow {
  return ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(key)
}

/**
 * The line an arrow key moves to from `line`. Left and right go to the next
 * line of the same kind. Up and down go to the closest line in the row of
 * lines above or below: from a line across to a line down, and back. At the
 * edge, `line` itself.
 */
export function lineAfterKey(line: Line, key: Arrow, size: number): Line {
  const { dir, col, row } = line
  const next = (() => {
    switch (key) {
      case 'ArrowLeft':
        return { dir, col: col - 1, row }
      case 'ArrowRight':
        return { dir, col: col + 1, row }
      case 'ArrowUp':
        return dir === 'across'
          ? { dir: 'down' as const, col, row: row - 1 }
          : { dir: 'across' as const, col: Math.min(col, size - 1), row }
      case 'ArrowDown':
        return dir === 'across'
          ? { dir: 'down' as const, col, row }
          : { dir: 'across' as const, col: Math.min(col, size - 1), row: row + 1 }
    }
  })()
  return onBoard(next, size) ? next : line
}
