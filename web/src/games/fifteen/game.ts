/**
 * The logic of the 15 Puzzle as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Cell, Direction, Tiles } from './types.ts'

/** The row and column of the place `index` in a puzzle `size` tiles wide. */
export function cellOf(index: number, size: number): Cell {
  return { row: Math.floor(index / size), col: index % size }
}

/** The index of the gap, which the list stores as a 0. */
export function findGap(tiles: Tiles): number {
  return tiles.indexOf(0)
}

/** The tiles with the one at `index` and the gap swapped, wherever they are. */
export function slide(tiles: Tiles, index: number): Tiles {
  const gap = findGap(tiles)
  const result = [...tiles]
  result[gap] = tiles[index]
  result[index] = 0
  return result
}

/** Whether the tile at `index` is right next to the gap, not diagonally. */
export function canSlide(tiles: Tiles, index: number, size: number): boolean {
  const tile = cellOf(index, size)
  const gap = cellOf(findGap(tiles), size)
  return Math.abs(tile.row - gap.row) + Math.abs(tile.col - gap.col) === 1
}

/** Whole seconds as minutes and seconds, such as 1:05. */
export function formatTime(seconds: number): string {
  const minutes = Math.floor(seconds / 60)
  return `${minutes}:${String(seconds % 60).padStart(2, '0')}`
}

/** Whether the tiles are in order: 1 first, and the gap last. */
export function isSolved(tiles: Tiles): boolean {
  return tiles.slice(0, -1).every((tile, index) => tile === index + 1)
}

/**
 * The tiles after `moves` random slides. Every slide can be undone, so the
 * puzzle can always be solved.
 */
export function shuffle(
  tiles: Tiles,
  moves: number,
  size: number,
  random: () => number = Math.random,
): Tiles {
  let result = tiles
  for (let move = 0; move < moves; move++) {
    const choices: number[] = []
    for (let index = 0; index < result.length; index++) {
      if (canSlide(result, index, size)) choices.push(index)
    }
    result = slide(result, choices[Math.floor(random() * choices.length)])
  }
  return result
}

/**
 * The index of the tile that an arrow key slides into the gap: the one on the
 * other side of the gap from where the arrow points. -1 if there is none.
 */
export function tileForArrow(
  tiles: Tiles,
  direction: Direction,
  size: number,
): number {
  const gap = cellOf(findGap(tiles), size)
  const row = gap.row - direction.row
  const col = gap.col - direction.col
  if (row < 0 || row >= size || col < 0 || col >= size) return -1
  return row * size + col
}

/**
 * The tiles after a click on the one at `index`. If it's in the gap's row or
 * column, it slides towards the gap along with every tile in between.
 */
export function slideLine(tiles: Tiles, index: number, size: number): Tiles {
  const gap = cellOf(findGap(tiles), size)
  const tile = cellOf(index, size)
  if (gap.row !== tile.row && gap.col !== tile.col) return tiles

  const direction = {
    row: Math.sign(gap.row - tile.row),
    col: Math.sign(gap.col - tile.col),
  }
  const distance = Math.abs(gap.row - tile.row) + Math.abs(gap.col - tile.col)
  let result = tiles
  for (let step = 0; step < distance; step++) {
    result = slide(result, tileForArrow(result, direction, size))
  }
  return result
}
