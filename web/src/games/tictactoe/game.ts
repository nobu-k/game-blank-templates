/**
 * The logic of Tic-Tac-Toe as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { LINES } from './types.ts'
import type { Board, Line, Mark } from './types.ts'

/** The board with `mark` on `square`, or the same board if it's taken. */
export function placeMark(board: Board, square: number, mark: Mark): Board {
  if (board[square] !== null) return board
  const next = [...board]
  next[square] = mark
  return next
}

/**
 * Whose turn it is. X begins, so it's X's turn whenever both have played
 * equally often.
 */
export function nextMark(board: Board): Mark {
  const xs = board.filter((mark) => mark === 'X').length
  const os = board.filter((mark) => mark === 'O').length
  return xs === os ? 'X' : 'O'
}

/** The numbers of the squares without a mark, from low to high. */
export function emptySquares(board: Board): number[] {
  const empty: number[] = []
  board.forEach((mark, square) => {
    if (mark === null) empty.push(square)
  })
  return empty
}

/** Whether the three squares of `line` hold the same mark. */
export function threeInARow(board: Board, line: Line): boolean {
  const [a, b, c] = line
  return board[a] !== null && board[a] === board[b] && board[a] === board[c]
}

/** The mark with three in a row, or null if nobody has one. */
export function winner(board: Board): Mark | null {
  for (const line of LINES) {
    if (threeInARow(board, line)) return board[line[0]]
  }
  return null
}

/** Whether every square has a mark. */
export function isFull(board: Board): boolean {
  return emptySquares(board).length === 0
}

/** A square where `mark` gets three in a row at once, or -1 if none does. */
export function winningMove(board: Board, mark: Mark): number {
  for (const square of emptySquares(board)) {
    if (winner(placeMark(board, square, mark)) === mark) return square
  }
  return -1
}

/**
 * How the game ends for `mark` if both players play perfectly from here: 1 if
 * `mark` wins, 0 for a draw and -1 if `mark` loses.
 */
export function minimax(board: Board, mark: Mark): number {
  const won = winner(board)
  if (won !== null) return won === mark ? 1 : -1
  if (isFull(board)) return 0

  const turn = nextMark(board)
  const scores = emptySquares(board).map((square) =>
    minimax(placeMark(board, square, turn), mark),
  )
  return turn === mark ? Math.max(...scores) : Math.min(...scores)
}
