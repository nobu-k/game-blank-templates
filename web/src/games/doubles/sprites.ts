/**
 * Follows the tiles from one board to the next, so each one can slide to its
 * new square. The steps only deal in numbers; this works out which tile went
 * where, the way the rules say they move.
 */
import type { Board, Cell, Direction } from './types.ts'

export interface Sprite extends Cell {
  /** Stays the same while the tile is on the board. */
  readonly key: number
  readonly value: number
  /**
   * still: stayed on its square. slid: moved to another. merged: made by two
   * tiles that met there. gone: one of those two, under the merged one.
   * added: new on the board.
   */
  readonly kind: 'still' | 'slid' | 'merged' | 'gone' | 'added'
}

export interface Layout {
  readonly sprites: readonly Sprite[]
  /** The key for the next new tile. */
  readonly nextKey: number
}

const isTile = (value: unknown): value is number =>
  typeof value === 'number' && value > 0

/** Every tile on the board, all of them new. */
export function freshLayout(board: Board, nextKey = 0): Layout {
  const sprites: Sprite[] = []
  board.forEach((row, rowIndex) =>
    row.forEach((value, col) => {
      if (isTile(value)) {
        sprites.push({ key: nextKey++, value, row: rowIndex, col, kind: 'added' })
      }
    }),
  )
  return { sprites, nextKey }
}

/** Keeps the tiles that have the same number on the same square; the rest are new. */
export function matchLayout(layout: Layout, board: Board): Layout {
  const old = new Map(
    layout.sprites
      .filter((sprite) => sprite.kind !== 'gone')
      .map((sprite) => [`${sprite.row},${sprite.col}`, sprite]),
  )
  let { nextKey } = layout
  const sprites: Sprite[] = []
  board.forEach((row, rowIndex) =>
    row.forEach((value, col) => {
      if (!isTile(value)) return
      const same = old.get(`${rowIndex},${col}`)
      sprites.push(
        same?.value === value
          ? { ...same, kind: 'still' }
          : { key: nextKey++, value, row: rowIndex, col, kind: 'added' },
      )
    }),
  )
  return { sprites, nextKey }
}

/** The squares of one line of the board, from the edge the tiles slide to. */
function lineOf(direction: Direction, index: number, size: number): Cell[] {
  return Array.from({ length: size }, (_, step) => {
    const back = size - 1 - step
    switch (direction) {
      case 'left':
        return { row: index, col: step }
      case 'right':
        return { row: index, col: back }
      case 'up':
        return { row: step, col: index }
      case 'down':
        return { row: back, col: index }
    }
  })
}

/**
 * Where the tiles of `layout` went when they slid `direction` and made
 * `board`, with a new tile on `added`. If the boards don't fit together that
 * way, as with unfinished steps in learning mode, tiles that stayed put keep
 * their place and the rest appear anew.
 */
export function moveLayout(
  layout: Layout,
  board: Board,
  direction: Direction,
  added: Cell | null,
): Layout {
  const size = board.length
  const at = new Map(
    layout.sprites
      .filter((sprite) => sprite.kind !== 'gone')
      .map((sprite) => [`${sprite.row},${sprite.col}`, sprite]),
  )
  const valueAt = ({ row, col }: Cell) =>
    added?.row === row && added.col === col ? 0 : board[row]?.[col]

  let { nextKey } = layout
  const sprites: Sprite[] = []
  for (let index = 0; index < size; index++) {
    const line = lineOf(direction, index, size)
    const from = line.flatMap((cell) => at.get(`${cell.row},${cell.col}`) ?? [])
    let next = 0
    let packed = true
    for (const cell of line) {
      const value = valueAt(cell)
      if (!isTile(value)) {
        packed = false
        continue
      }
      const [first, second] = [from[next], from[next + 1]]
      if (!packed || !first) return matchLayout(layout, board)
      if (first.value === value) {
        const kind = first.row === cell.row && first.col === cell.col ? 'still' : 'slid'
        sprites.push({ ...first, ...cell, kind })
        next += 1
      } else if (second?.value === first.value && first.value * 2 === value) {
        sprites.push(
          { ...first, ...cell, kind: 'gone' },
          { ...second, ...cell, kind: 'gone' },
          { key: nextKey++, value, ...cell, kind: 'merged' },
        )
        next += 2
      } else {
        return matchLayout(layout, board)
      }
    }
    if (next !== from.length) return matchLayout(layout, board)
  }

  const value = added && board[added.row]?.[added.col]
  if (added && isTile(value)) {
    sprites.push({ key: nextKey++, value, ...added, kind: 'added' })
  }
  return { sprites, nextKey }
}
