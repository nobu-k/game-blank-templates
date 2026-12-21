/** Wells written and drawn as text, for the tests and the checks in learn/. */
import { BOX_SIZES, COLS, ROWS, SHAPES } from './types.ts'
import type { Cell, Piece, Shape, Square, Well } from './types.ts'

const isShape = (mark: unknown): mark is Shape =>
  SHAPES.includes(mark as Shape)

/**
 * A well from a picture of its bottom rows, one line per row, with a shape's
 * letter for a block and . for an empty square. The rows above are empty:
 *
 *     wellFrom(`
 *       . . . . . . . . . .
 *       L L L . . . . . I I
 *     `)
 */
export function wellFrom(picture: string): Well {
  const lines = picture
    .trim()
    .split('\n')
    .map((line) => line.trim().split(/\s+/))
  const empty = Array.from({ length: ROWS - lines.length }, () =>
    Array<Square>(COLS).fill(null),
  )
  return [
    ...empty,
    ...lines.map((line) => line.map((mark) => (isShape(mark) ? mark : null))),
  ]
}

/** The cells of the well a piece is on. The same as `cellsOf` in game.ts. */
export function cellsIn(piece: Piece): Cell[] {
  return piece.blocks.map(({ col, row }) => ({
    col: piece.col + col,
    row: piece.row + row,
  }))
}

function markOf(square: unknown): string {
  if (square === null) return '.'
  return isShape(square) ? square : '?'
}

/**
 * Draws the bottom of the well, from the row above the highest block, with
 * numbered columns and rows. Letters are blocks, . is empty, # marks `cells`
 * (such as a piece's) and ? anything that isn't a shape or null.
 */
export function drawWell(well: Well, cells: readonly Cell[] = []): string {
  if (!Array.isArray(well)) return `not a list of rows, but ${String(well)}`
  const marked = new Set(cells.map(({ col, row }) => `${col}:${row}`))
  const isUsed = (row: unknown, index: number) =>
    !Array.isArray(row) ||
    row.some((square) => square !== null) ||
    cells.some((cell) => cell.row === index)
  const firstUsed = well.findIndex(isUsed)
  const from =
    firstUsed === -1
      ? Math.max(well.length - 3, 0)
      : Math.max(firstUsed - 1, 0)

  const numbers = Array.from({ length: COLS }, (_, col) => ` ${col}`)
  const lines = [`col   ${numbers.join('')}`]
  if (from > 0) lines.push(`(rows 0 to ${from - 1} are empty)`)
  for (let index = from; index < well.length; index++) {
    const row: unknown = well[index]
    const label = `row ${String(index).padStart(2)}`
    if (!Array.isArray(row)) {
      lines.push(`${label} not a row, but ${String(row)}`)
      continue
    }
    const squares = row.map((square, col) =>
      marked.has(`${col}:${index}`) ? '#' : markOf(square),
    )
    const note =
      row.length === COLS ? '' : `  (${row.length} squares, not ${COLS})`
    const marks = squares.map((mark) => ` ${mark}`).join('')
    lines.push(`${label} ${marks}${note}`)
  }
  if (well.length !== ROWS) lines.push(`(${well.length} rows, not ${ROWS})`)
  return lines.join('\n')
}

/** A cell as code: `{ col: 1, row: 2 }`. */
export function describeCell(cell: Cell | undefined): string {
  return cell ? `{ col: ${cell.col}, row: ${cell.row} }` : 'undefined'
}

/** One cell per line, sorted, because their order doesn't matter. */
export function describeCells(cells: readonly Cell[]): string {
  if (!Array.isArray(cells)) return String(cells)
  if (cells.length === 0) return 'an empty list'
  return [...cells]
    .sort((a, b) => a.row - b.row || a.col - b.col)
    .map(describeCell)
    .join('\n')
}

/** A piece's blocks drawn in its box, # for a block. */
export function drawBox(piece: Piece): string {
  const { blocks } = piece
  if (!Array.isArray(blocks)) return `blocks: ${String(blocks)}`
  const size = BOX_SIZES[piece.shape] ?? 4
  const isInBox = blocks.every(
    ({ col, row }) =>
      Number.isInteger(col) &&
      Number.isInteger(row) &&
      col >= 0 &&
      col < size &&
      row >= 0 &&
      row < size,
  )
  if (!isInBox) return `blocks outside the box:\n${describeCells(blocks)}`
  const has = (col: number, row: number) =>
    blocks.some((block) => block.col === col && block.row === row)
  const rows = Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) => (has(col, row) ? '#' : '.')),
  )
  const drawing = rows.map((marks) => marks.join(' ')).join('\n')
  return blocks.length === 4
    ? drawing
    : `${drawing}\n(${blocks.length} blocks, not 4)`
}

/** A piece: its shape, where its box is, and its blocks drawn in the box. */
export function describePiece(piece: Piece | undefined): string {
  if (!piece) return 'undefined'
  return `${piece.shape} piece at ${describeCell(piece)}\n${drawBox(piece)}`
}
