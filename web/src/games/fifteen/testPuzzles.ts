import type { Tiles } from './types.ts'

/**
 * Reads a puzzle from a drawing that looks like the screen, one row per line,
 * with `.` for the gap.
 */
export function puzzleFrom(drawing: string): Tiles {
  return drawing
    .trim()
    .split(/\s+/)
    .map((tile) => (tile === '.' ? 0 : Number(tile)))
}

/** Draws a puzzle the way `puzzleFrom` reads it. */
export function draw(tiles: Tiles, size: number): string {
  const width = String(size * size - 1).length
  return Array.from({ length: Math.ceil(tiles.length / size) }, (_, row) =>
    tiles
      .slice(row * size, row * size + size)
      .map((tile) => (tile === 0 ? '.' : String(tile)).padStart(width))
      .join(' '),
  ).join('\n')
}

/** Whether `tiles` holds every number from 0 up to its length once. */
export function isComplete(tiles: Tiles): boolean {
  return [...tiles].sort((a, b) => a - b).every((tile, index) => tile === index)
}

/**
 * Whether slides can put the tiles in order. Half of all orders can't be
 * solved: it depends on how many pairs of tiles are the wrong way round, and,
 * in puzzles with an even size, on the row of the gap.
 */
export function isSolvable(tiles: Tiles, size: number): boolean {
  const numbers = tiles.filter((tile) => tile !== 0)
  let swapped = 0
  numbers.forEach((tile, index) => {
    swapped += numbers.slice(index + 1).filter((later) => later < tile).length
  })
  if (size % 2 === 1) return swapped % 2 === 0
  const gapRow = Math.floor(tiles.indexOf(0) / size)
  return (swapped + gapRow) % 2 === 1
}
