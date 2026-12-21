/**
 * The logic of Falling Blocks as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { BOX_SIZES, COLS, ROWS, SHAPES } from './types.ts'
import type { Cell, Draw, Piece, Shape, Square, Well } from './types.ts'

/** The piece moved `dx` columns to the right and `dy` rows down. */
export function movePiece(piece: Piece, dx: number, dy: number): Piece {
  return { ...piece, col: piece.col + dx, row: piece.row + dy }
}

/** The cells of the well that the piece's four blocks are on. */
export function cellsOf(piece: Piece): Cell[] {
  return piece.blocks.map(({ col, row }) => ({
    col: piece.col + col,
    row: piece.row + row,
  }))
}

/** Whether every one of `cells` is inside the well and empty. */
export function fits(well: Well, cells: readonly Cell[]): boolean {
  return cells.every(
    ({ col, row }) =>
      col >= 0 &&
      col < COLS &&
      row >= 0 &&
      row < ROWS &&
      well[row][col] === null,
  )
}

/** The well with the piece's blocks in it, each marked with its shape. */
export function lockPiece(well: Well, piece: Piece): Well {
  const rows = well.map((row) => [...row])
  for (const { col, row } of cellsOf(piece)) rows[row][col] = piece.shape
  return rows
}

/** How many rows the piece can fall before it lands. */
export function dropDistance(well: Well, piece: Piece): number {
  let distance = 0
  while (
    distance < ROWS &&
    fits(well, cellsOf(movePiece(piece, 0, distance + 1)))
  ) {
    distance++
  }
  return distance
}

/** The piece turned a quarter turn clockwise in its box. */
export function rotate(piece: Piece): Piece {
  const size = BOX_SIZES[piece.shape]
  return {
    ...piece,
    blocks: piece.blocks.map(({ col, row }) => ({
      col: size - 1 - row,
      row: col,
    })),
  }
}

/**
 * Where a piece that was just turned can go: where it is, or else one or two
 * columns to the side. Undefined if none of those places fits.
 */
export function wallKick(well: Well, piece: Piece): Piece | undefined {
  for (const dx of [0, -1, 1, -2, 2]) {
    const moved = movePiece(piece, dx, 0)
    if (fits(well, cellsOf(moved))) return moved
  }
  return undefined
}

/** The numbers of the rows that have no empty square, from the top down. */
export function fullRows(well: Well): number[] {
  const full: number[] = []
  well.forEach((row, index) => {
    if (row.every((square) => square !== null)) full.push(index)
  })
  return full
}

/** The well without `rows`, and with as many empty rows on top instead. */
export function clearRows(well: Well, rows: readonly number[]): Well {
  const kept = well.filter((_, index) => !rows.includes(index))
  const empty = Array.from({ length: well.length - kept.length }, () =>
    Array<Square>(COLS).fill(null),
  )
  return [...empty, ...kept]
}

/** Points for clearing `lines` rows at once at `level`. */
export function scoreFor(lines: number, level: number): number {
  return 100 * lines * lines * level
}

/** How many rows a second pieces fall at `level`. */
export function speedFor(level: number): number {
  return Math.min(1 + (level - 1) / 2, 10)
}

/**
 * The next shape, picked at random from the shapes left in `bag`, and the
 * bag without it. An empty bag is filled with all seven shapes first.
 */
export function nextFromBag(
  bag: readonly Shape[],
  random: () => number = Math.random,
): Draw {
  const shapes = bag.length > 0 ? bag : SHAPES
  const index = Math.floor(random() * shapes.length)
  return {
    shape: shapes[index],
    bag: shapes.filter((_, each) => each !== index),
  }
}
