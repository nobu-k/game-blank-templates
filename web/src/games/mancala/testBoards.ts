/**
 * Boards drawn as text, for the checks in learn/ and the tests. Nothing here
 * uses the functions in game.ts, so a check can never be wrong because a step is.
 */
import type { Board, Player } from './types.ts'

/**
 * Builds a board from a drawing that looks like it:
 *
 *        2   0   5   3   1   4
 *    6                          10
 *        1   0   1   4   2   0
 *
 * The top row is purple's pits, 12 to 7 from left to right. The middle row
 * is purple's store, 13, on the left, and green's, 6, on the right. The
 * bottom row is green's pits, 0 to 5. Brackets around a number are ignored.
 */
export function boardFrom(drawing: string): number[] {
  const [top, stores, bottom] = drawing
    .split('\n')
    .map((row) => row.replace(/[[\]]/g, ' ').trim())
    .filter((row) => row !== '')
    .map((row) => row.split(/\s+/).map(Number))
  const board = Array<number>(14).fill(0)
  top.forEach((stones, index) => (board[12 - index] = stones))
  bottom.forEach((stones, index) => (board[index] = stones))
  board[13] = stores[0]
  board[6] = stores[1]
  return board
}

/** One pit or store, four characters wide: `  4 `, or `[ 4]` if it's marked. */
function cell(value: unknown, isMarked: boolean): string {
  const text = String(value).padStart(2)
  return isMarked ? `[${text}]` : ` ${text} `
}

/**
 * Draws a board the way `boardFrom` reads it. `marked` puts brackets around
 * one pit or store.
 */
export function drawBoard(board: Board, marked?: number): string {
  if (!Array.isArray(board)) return String(board)
  const at = (index: number) => cell(board[index], index === marked)
  const row = (pits: number[]) => '    ' + pits.map(at).join('')
  const rows = [
    row([12, 11, 10, 9, 8, 7]),
    at(13) + ' '.repeat(24) + at(6),
    row([0, 1, 2, 3, 4, 5]),
  ].map((text) => text.trimEnd())
  if (board.length !== 14) {
    rows.push(`(${board.length} numbers instead of 14)`)
  }
  return rows.join('\n')
}

/** The number of each pit and store, where its stones would be. */
export const PIT_NUMBERS = drawBoard(
  Array.from({ length: 14 }, (_, pit) => pit),
)

const pitsFor = (player: Player) =>
  player === 'green' ? [0, 1, 2, 3, 4, 5] : [7, 8, 9, 10, 11, 12]
const storeFor = (player: Player) => (player === 'green' ? 6 : 13)

/** Sows by the rules, without the functions in game.ts. */
export function playOut(
  board: Board,
  pit: number,
  player: Player,
): { board: number[]; last: number } {
  const next = [...board]
  const skip = storeFor(player === 'green' ? 'purple' : 'green')
  let stones = next[pit]
  let last = pit
  next[pit] = 0
  while (stones > 0) {
    last = (last + 1) % 14
    if (last === skip) continue
    next[last] += 1
    stones -= 1
  }
  return { board: next, last }
}

/**
 * What sowing `pit` does for `player`: their last stone lands in their
 * store, it captures, or neither.
 */
export function moveKind(
  board: Board,
  pit: number,
  player: Player,
): 'again' | 'capture' | 'plain' {
  const { board: sown, last } = playOut(board, pit, player)
  if (last === storeFor(player)) return 'again'
  if (pitsFor(player).includes(last) && sown[last] === 1) return 'capture'
  return 'plain'
}

/** The pits of `player` that hold stones. */
export function pitsWithStones(board: Board, player: Player): number[] {
  return pitsFor(player).filter((pit) => board[pit] > 0)
}
