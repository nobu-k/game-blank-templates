/**
 * The logic of Reversi as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { DIRECTIONS, SIZE } from './types.ts'
import type {
  Board,
  Cell,
  Direction,
  DiscCounts,
  Player,
  Square,
} from './types.ts'

/** The disc at `cell`, or null if its square is empty or off the board. */
export function pieceAt(board: Board, { col, row }: Cell): Square {
  return board[row]?.[col] ?? null
}

/** The cell one step from `cell` in `direction`, on the board or not. */
export function nextCell(cell: Cell, direction: Direction): Cell {
  return { col: cell.col + direction.col, row: cell.row + direction.row }
}

/** The board with a disc of `player` on every one of `cells`. */
export function placeDiscs(
  board: Board,
  cells: readonly Cell[],
  player: Player,
): Board {
  const next = board.map((squares) => [...squares])
  for (const { col, row } of cells) next[row][col] = player
  return next
}

/**
 * The discs that a disc of `player` on `cell` would flip in one direction: a
 * line of the other player's discs that ends in one of `player`'s own.
 */
export function flipsInDirection(
  board: Board,
  cell: Cell,
  direction: Direction,
  player: Player,
): Cell[] {
  const line: Cell[] = []
  let current = cell
  for (let steps = 1; steps < SIZE; steps++) {
    current = nextCell(current, direction)
    const piece = pieceAt(board, current)
    if (piece === null) return []
    if (piece === player) return line
    line.push(current)
  }
  return []
}

/** Every disc that a disc of `player` on `cell` would flip. */
export function flipsFor(board: Board, cell: Cell, player: Player): Cell[] {
  return DIRECTIONS.flatMap((direction) =>
    flipsInDirection(board, cell, direction, player),
  )
}

/** The empty cells where `player` flips something, row by row. */
export function legalMoves(board: Board, player: Player): Cell[] {
  const moves: Cell[] = []
  for (let row = 0; row < SIZE; row++) {
    for (let col = 0; col < SIZE; col++) {
      const cell = { col, row }
      if (
        pieceAt(board, cell) === null &&
        flipsFor(board, cell, player).length > 0
      ) {
        moves.push(cell)
      }
    }
  }
  return moves
}

export function countDiscs(board: Board): DiscCounts {
  const counts = { yellow: 0, purple: 0 }
  for (const squares of board) {
    for (const square of squares) {
      if (square !== null) counts[square] += 1
    }
  }
  return counts
}

/**
 * Whose turn it is after `player` has moved: the other player's if they can
 * move, else `player`'s again, or null when neither can: the game is over.
 */
export function nextPlayer(board: Board, player: Player): Player | null {
  const other = player === 'yellow' ? 'purple' : 'yellow'
  if (legalMoves(board, other).length > 0) return other
  if (legalMoves(board, player).length > 0) return player
  return null
}

/** The first of the moves that flip the most discs, or null if there's none. */
export function mostFlips(board: Board, player: Player): Cell | null {
  let best: Cell | null = null
  let bestCount = 0
  for (const move of legalMoves(board, player)) {
    const count = flipsFor(board, move, player).length
    if (count > bestCount) {
      best = move
      bestCount = count
    }
  }
  return best
}

/**
 * How good a square is to have: corners are the best, the squares next to
 * them the worst, and the rest of the edge is better than the middle.
 */
export function squareValue({ col, row }: Cell): number {
  const isEdge = (index: number) => index === 0 || index === SIZE - 1
  const isNearEdge = (index: number) => index <= 1 || index >= SIZE - 2
  if (isEdge(col) && isEdge(row)) return 10
  if (isNearEdge(col) && isNearEdge(row)) return -2
  if (isEdge(col) || isEdge(row)) return 1
  return 0
}
