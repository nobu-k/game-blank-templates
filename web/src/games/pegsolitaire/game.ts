/**
 * The logic of Peg Solitaire as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { SIZE } from './types.ts'
import type { Board, Cell } from './types.ts'

/** Whether `cell` is one of the 33 holes of the cross-shaped board. */
export function isOnBoard({ col, row }: Cell): boolean {
  const isInSquare = col >= 0 && col < SIZE && row >= 0 && row < SIZE
  const isInMiddleColumns = col >= 2 && col <= 4
  const isInMiddleRows = row >= 2 && row <= 4
  return isInSquare && (isInMiddleColumns || isInMiddleRows)
}

/** Whether there is a peg at `cell`. Cells off the board have none. */
export function pegAt(board: Board, { col, row }: Cell): boolean {
  return board[row]?.[col] === true
}

/** The cell halfway between two others. */
export function middleOf(from: Cell, to: Cell): Cell {
  return { col: (from.col + to.col) / 2, row: (from.row + to.row) / 2 }
}

/**
 * Whether the peg at `from` can jump to `to`: two holes away in a straight
 * line, over a peg, into an empty hole.
 */
export function canJump(board: Board, from: Cell, to: Cell): boolean {
  const cols = Math.abs(to.col - from.col)
  const rows = Math.abs(to.row - from.row)
  const isTwoInLine = (cols === 2 && rows === 0) || (cols === 0 && rows === 2)
  if (!isTwoInLine) return false
  return (
    pegAt(board, from) &&
    isOnBoard(to) &&
    !pegAt(board, to) &&
    pegAt(board, middleOf(from, to))
  )
}

/** The board after the peg at `from` jumps over another one to `to`. */
export function jump(board: Board, from: Cell, to: Cell): Board {
  const next = board.map((pegs) => [...pegs])
  next[from.row][from.col] = false
  next[to.row][to.col] = true
  const middle = middleOf(from, to)
  next[middle.row][middle.col] = false
  return next
}

/** The holes the peg at `cell` can jump to. */
export function jumpsFrom(board: Board, cell: Cell): Cell[] {
  const { col, row } = cell
  const landings = [
    { col: col - 2, row },
    { col: col + 2, row },
    { col, row: row - 2 },
    { col, row: row + 2 },
  ]
  return landings.filter((to) => canJump(board, cell, to))
}

/** How many pegs are on the board. */
export function pegsLeft(board: Board): number {
  return board.flat().filter((peg) => peg).length
}

/** Whether any peg on the board can still jump. */
export function anyJumpLeft(board: Board): boolean {
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      if (jumpsFrom(board, { col, row }).length > 0) return true
    }
  }
  return false
}

/** A word or two about how well a game went. */
export function ratingFor(pegs: number, pegInCenter: boolean): string {
  if (pegs === 1 && pegInCenter) return 'Perfect!'
  if (pegs === 1) return 'Excellent'
  if (pegs === 2) return 'Very good'
  if (pegs <= 4) return 'Good'
  return 'Keep trying'
}

/** The boards without the last one, but never without the first. */
export function undo(history: readonly Board[]): readonly Board[] {
  return history.length > 1 ? history.slice(0, -1) : history
}
