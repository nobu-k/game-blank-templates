/**
 * The logic of Doubles as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type {
  Board,
  Cell,
  Direction,
  GameState,
  MergedRow,
  Moved,
  Row,
} from './types.ts'

/** Every empty square, row by row from the top, and left to right in a row. */
export function emptyCells(board: Board): Cell[] {
  const cells: Cell[] = []
  for (let row = 0; row < board.length; row++) {
    for (let col = 0; col < board[row].length; col++) {
      if (board[row][col] === 0) cells.push({ row, col })
    }
  }
  return cells
}

/**
 * The board with a new tile on a random empty square: a 2, or a 4 about one
 * time in ten. A full board stays as it is.
 */
export function addRandomTile(
  board: Board,
  random: () => number = Math.random,
): Board {
  const cells = emptyCells(board)
  if (cells.length === 0) return board
  const cell = cells[Math.floor(random() * cells.length)]
  const next = board.map((row) => [...row])
  next[cell.row][cell.col] = random() < 0.9 ? 2 : 4
  return next
}

/** The row with its tiles packed to the left, in the same order. */
export function slideRow(row: Row): Row {
  const tiles = row.filter((value) => value !== 0)
  while (tiles.length < row.length) tiles.push(0)
  return tiles
}

/**
 * A packed row with each pair of equal neighbors merged, from the left, each
 * tile at most once, then packed again. Every merged tile scores its number.
 */
export function mergeRow(row: Row): MergedRow {
  const result = [...row]
  let points = 0
  for (let index = 0; index < result.length - 1; index++) {
    if (result[index] !== 0 && result[index] === result[index + 1]) {
      result[index] *= 2
      result[index + 1] = 0
      points += result[index]
    }
  }
  return { row: slideRow(result), points }
}

/** Every row slid and merged to the left, and the points of all of them. */
export function moveLeft(board: Board): Moved {
  const rows: Row[] = []
  let points = 0
  for (const row of board) {
    const merged = mergeRow(slideRow(row))
    rows.push(merged.row)
    points += merged.points
  }
  return { board: rows, points }
}

/** The board turned a quarter turn clockwise: the left column becomes the top row. */
export function rotate(board: Board): Board {
  return board.map((_, index) => board.map((row) => row[index]).reverse())
}

/** Turns the board until `direction` points left, moves left, and turns it back. */
export function move(board: Board, direction: Direction): Moved {
  const turns = { left: 0, down: 1, right: 2, up: 3 }[direction]
  let turned = board
  for (let turn = 0; turn < turns; turn++) turned = rotate(turned)
  const moved = moveLeft(turned)
  let result = moved.board
  for (let turn = turns; turn < 4; turn++) result = rotate(result)
  return { board: result, points: moved.points }
}

/** Whether some move would still change the board. */
export function canMove(board: Board): boolean {
  if (emptyCells(board).length > 0) return true
  return moveLeft(board).points > 0 || moveLeft(rotate(board)).points > 0
}

/** The highest number on the board, or 0 if it is empty. */
export function highestTile(board: Board): number {
  return Math.max(0, ...board.flat())
}

/** The state before the last move, or the same state if there is none to take back. */
export function undo(state: GameState): GameState {
  if (!state.previous) return state
  return { ...state, present: state.previous, previous: null }
}
