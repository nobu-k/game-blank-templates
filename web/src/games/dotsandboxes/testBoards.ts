/**
 * Games drawn as text, for the checks in learn/ and the tests. Nothing here
 * uses the functions in game.ts, so a check can never be wrong because a step is.
 */
import type { Box, GameState, Line, Owners, Player } from './types.ts'

/**
 * Builds a game from a drawing that looks like the board:
 *
 *     ·───·───·
 *     │ B │
 *     ·───·   ·
 *         │ R
 *     ·   ·───·
 *
 * `·` are the dots, `───` and `│` the lines that are drawn, and B or R the
 * owner of a box: blue or red. The number of dots in the top row sets the
 * size. Rows may be indented and may leave out spaces at the end.
 */
export function gameFrom(drawing: string, turn: Player = 'blue'): GameState {
  const rows = drawing.split('\n')
  while (rows.length > 0 && rows[0].trim() === '') rows.shift()
  while (rows.length > 0 && rows[rows.length - 1].trim() === '') rows.pop()
  const indent = rows[0].indexOf('·')
  const text = rows.map((row) => row.slice(indent))
  const size = [...text[0]].filter((char) => char === '·').length - 1

  const lines: Line[] = []
  const owners = Array.from({ length: size }, () =>
    Array<Player | null>(size).fill(null),
  )
  text.forEach((chars, index) => {
    const row = Math.floor(index / 2)
    if (index % 2 === 0) {
      for (let col = 0; col < size; col++) {
        if (chars.slice(4 * col + 1, 4 * col + 4).includes('─')) {
          lines.push({ dir: 'across', col, row })
        }
      }
      return
    }
    for (let col = 0; col <= size; col++) {
      if (chars[4 * col] === '│') lines.push({ dir: 'down', col, row })
      const owner = chars[4 * col + 2]
      if (col < size && owner === 'B') owners[row][col] = 'blue'
      if (col < size && owner === 'R') owners[row][col] = 'red'
    }
  })
  return { size, lines, owners, turn }
}

/** Builds the owners from a drawing such as `B R . / . . R`, top row first. */
export function ownersFrom(drawing: string): Owners {
  return drawing.split('/').map((row) =>
    row
      .trim()
      .split(/\s+/)
      .map((owner) => (owner === 'B' ? 'blue' : owner === 'R' ? 'red' : null)),
  )
}

/** Draws owners the way `ownersFrom` reads them, one row per line. */
export function drawOwners(owners: Owners): string {
  if (!Array.isArray(owners)) return String(owners)
  return owners
    .map((row) =>
      Array.isArray(row)
        ? row
            .map((owner) =>
              owner === 'blue' ? 'B' : owner === 'red' ? 'R' : '.',
            )
            .join(' ')
        : String(row),
    )
    .join('\n')
}

const sameLine = (a: Line, b: Line) =>
  a?.dir === b.dir && a?.col === b.col && a?.row === b.row

/** Whether `lines` has a line equal to `line`. */
export function hasLine(lines: readonly Line[], line: Line): boolean {
  return lines.some((each) => sameLine(each, line))
}

/** The four sides of a box. */
export function sidesOf({ col, row }: Box): Line[] {
  return [
    { dir: 'across', col, row },
    { dir: 'across', col, row: row + 1 },
    { dir: 'down', col, row },
    { dir: 'down', col: col + 1, row },
  ]
}

/** The boxes on either side of a line that are on the board. */
export function boxesBeside({ dir, col, row }: Line, size: number): Box[] {
  const boxes =
    dir === 'across'
      ? [
          { col, row: row - 1 },
          { col, row },
        ]
      : [
          { col: col - 1, row },
          { col, row },
        ]
  return boxes.filter(
    (box) => box.col >= 0 && box.row >= 0 && box.col < size && box.row < size,
  )
}

export function countSides(lines: readonly Line[], box: Box): number {
  return sidesOf(box).filter((side) => hasLine(lines, side)).length
}

interface Drawable {
  readonly size: number
  readonly lines: readonly Line[]
  readonly owners?: Owners
}

/**
 * Draws a game the way `gameFrom` reads it. `marked` can point out one line,
 * drawn as `═══` or `║`, or one box, which gets a `?`.
 */
export function draw(
  { size, lines, owners }: Drawable,
  marked: { line?: Line; box?: Box } = {},
): string {
  const isMarked = (line: Line) => !!marked.line && sameLine(marked.line, line)
  const rows: string[] = []
  for (let row = 0; row <= size; row++) {
    let dots = '·'
    for (let col = 0; col < size; col++) {
      const line: Line = { dir: 'across', col, row }
      dots += isMarked(line) ? '═══' : hasLine(lines, line) ? '───' : '   '
      dots += '·'
    }
    rows.push(dots)
    if (row === size) break

    let boxes = ''
    for (let col = 0; col <= size; col++) {
      const line: Line = { dir: 'down', col, row }
      boxes += isMarked(line) ? '║' : hasLine(lines, line) ? '│' : ' '
      if (col === size) break
      const owner = owners?.[row]?.[col]
      const isBox = marked.box?.col === col && marked.box?.row === row
      const name = owner === 'blue' ? 'B' : owner === 'red' ? 'R' : ' '
      boxes += ` ${isBox ? '?' : name} `
    }
    rows.push(boxes)
  }
  return rows.map((row) => row.trimEnd()).join('\n')
}

/** Lines drawn on an empty board, and how many there are. */
export function drawLines(lines: readonly Line[], size: number): string {
  if (!Array.isArray(lines)) return String(lines)
  const count = `(${lines.length} ${lines.length === 1 ? 'line' : 'lines'})`
  return `${draw({ size, lines })}\n${count}`
}
