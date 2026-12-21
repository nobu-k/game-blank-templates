/**
 * Step 2: drop in a new tile
 *
 * A game starts with two tiles, and after every move another one appears, on
 * a random empty square. Most of them are 2s, but about one in ten is a 4.
 *
 * Right now this always puts a 2 on the first empty square, so every game
 * starts with two 2s in the top left corner. Make it random:
 *
 *   1. Pick a random square from `cells`. `random()` works just like
 *      `Math.random()`: it gives a number from 0 up to, but not including, 1,
 *      such as 0.7316. Multiply it by the number of cells and round down with
 *      `Math.floor`, and you have a random index into `cells`.
 *   2. Call `random()` once more for the number on the tile: if it is less
 *      than 0.9, put a 2 there, and otherwise a 4.
 *
 * Leave `board` as it is: the code below makes a copy, `next`, and puts the
 * tile on that.
 */
import type { Board } from '../../src/games/doubles/types.ts'
import { emptyCells } from './step01-emptyCells.ts'

export function addRandomTile(
  board: Board,
  random: () => number = Math.random,
): Board {
  const cells = emptyCells(board)
  if (cells.length === 0) return board
  // TODO: pick a random square, and put a 4 there one time in ten.
  const cell = cells[0]
  const next = board.map((row) => [...row])
  next[cell.row][cell.col] = 2
  return next
}
