/**
 * The logic of Lights Out as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Board, Cell } from './types.ts'

/** Whether the light at `cell` is on. */
export function isLit(board: Board, { col, row }: Cell): boolean {
  return board[row][col]
}

/** A new board with the light at `cell` switched. Cells off the board change nothing. */
export function flip(board: Board, { col, row }: Cell): Board {
  return board.map((lights, r) =>
    lights.map((lit, c) => (r === row && c === col ? !lit : lit)),
  )
}

/** The four cells that share an edge with this one, on the board or not. */
export function neighborsOf({ col, row }: Cell): Cell[] {
  return [
    { col: col - 1, row },
    { col: col + 1, row },
    { col, row: row - 1 },
    { col, row: row + 1 },
  ]
}

/** A new board on which the light at `cell` and its neighbors are switched. */
export function press(board: Board, cell: Cell): Board {
  let next = board
  for (const each of [cell, ...neighborsOf(cell)]) {
    next = flip(next, each)
  }
  return next
}

export function countLit(board: Board): number {
  return board.flat().filter((lit) => lit).length
}

export function isSolved(board: Board): boolean {
  return countLit(board) === 0
}

/**
 * A `size` × `size` puzzle made by pressing `presses` random lights of a dark
 * board. Pressing the same lights again solves it, so it can always be solved.
 */
export function randomPuzzle(
  size: number,
  presses: number,
  random: () => number = Math.random,
): Board {
  let board: Board = Array.from({ length: size }, () =>
    Array(size).fill(false),
  )
  for (let i = 0; i < presses; i++) {
    const col = Math.floor(random() * size)
    const row = Math.floor(random() * size)
    board = press(board, { col, row })
  }
  return board
}

/**
 * The presses of one light-chasing pass: row by row from the top, press the
 * light below every light that is on. Afterwards only the bottom row is lit.
 */
export function chaseHint(board: Board): Cell[] {
  const presses: Cell[] = []
  let next = board
  for (let row = 0; row < board.length - 1; row++) {
    for (let col = 0; col < board.length; col++) {
      if (isLit(next, { col, row })) {
        const below = { col, row: row + 1 }
        presses.push(below)
        next = press(next, below)
      }
    }
  }
  return presses
}
