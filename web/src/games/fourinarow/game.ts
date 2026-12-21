/**
 * The logic of Four in a Row as small pure functions, in the order in which
 * the exercises in learn/ build them up. Each is the solution to one exercise.
 */
import { COLS, DIRECTIONS, ROWS } from './types.ts'
import type { Board, Cell, Direction, Disc, Win } from './types.ts'

/** The row where a disc dropped into `col` lands, or -1 if `col` is full. */
export function lowestEmptyRow(board: Board, col: number): number {
  for (let row = ROWS - 1; row >= 0; row--) {
    if (board[row][col] === null) return row
  }
  return -1
}

/** The board with `disc` dropped into `col`, or the same board if it's full. */
export function dropDisc(board: Board, col: number, disc: Disc): Board {
  const row = lowestEmptyRow(board, col)
  if (row === -1) return board
  const next = board.map((cells) => [...cells])
  next[row][col] = disc
  return next
}

/**
 * Whose turn it is. Red begins, so it's red's turn whenever both have played
 * equally often.
 */
export function nextDisc(board: Board): Disc {
  const discs = board.flat()
  const reds = discs.filter((disc) => disc === 'red').length
  const yellows = discs.filter((disc) => disc === 'yellow').length
  return reds === yellows ? 'red' : 'yellow'
}

/** The columns that still have room, from left to right. */
export function validColumns(board: Board): number[] {
  const columns: number[] = []
  for (let col = 0; col < COLS; col++) {
    if (board[0][col] === null) columns.push(col)
  }
  return columns
}

/**
 * The four cells from `start` on in `direction`, if they all hold the same
 * disc, or an empty list if they don't.
 */
export function lineOfFour(
  board: Board,
  start: Cell,
  direction: Direction,
): Cell[] {
  const disc = board[start.row]?.[start.col]
  if (!disc) return []
  const cells: Cell[] = []
  for (let step = 0; step < 4; step++) {
    const col = start.col + step * direction.col
    const row = start.row + step * direction.row
    if (board[row]?.[col] !== disc) return []
    cells.push({ col, row })
  }
  return cells
}

/** Who has four in a row, and where, or null if nobody has. */
export function winner(board: Board): Win | null {
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const disc = board[row][col]
      if (disc === null) continue
      for (const direction of DIRECTIONS) {
        const cells = lineOfFour(board, { col, row }, direction)
        if (cells.length === 4) return { disc, cells }
      }
    }
  }
  return null
}

/** Whether every space has a disc. */
export function isFull(board: Board): boolean {
  return validColumns(board).length === 0
}

/** A column where `disc` gets four in a row at once, or -1 if none does. */
export function winningColumn(board: Board, disc: Disc): number {
  for (const col of validColumns(board)) {
    if (winner(dropDisc(board, col, disc))?.disc === disc) return col
  }
  return -1
}

/**
 * How the game goes for `disc` if both players play their best for the next
 * `depth` discs: 1 if `disc` surely wins by then, -1 if it surely loses,
 * and 0 if that's not decided yet, or it's a draw.
 */
export function minimax(board: Board, disc: Disc, depth: number): number {
  const won = winner(board)
  if (won !== null) return won.disc === disc ? 1 : -1
  if (depth === 0 || isFull(board)) return 0

  const turn = nextDisc(board)
  const results = validColumns(board).map((col) =>
    minimax(dropDisc(board, col, turn), disc, depth - 1),
  )
  return turn === disc ? Math.max(...results) : Math.min(...results)
}
