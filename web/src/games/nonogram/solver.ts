/**
 * Works out a puzzle from its clues alone, one line at a time, the way people
 * do: a square that is filled in every way a line's clue fits is filled for
 * sure, and one that is empty in every way is empty for sure. The game uses
 * it to pick Random puzzles that have one answer and need no guessing. It's
 * not one of the steps, so it doesn't use them.
 */
import type { Clue, Clues, Grid, Mark } from './types.ts'

/** What is known about a square: filled (true), empty (false) or not yet. */
type Known = boolean | null

/** Whether a clue is a list of whole numbers above 0 that fits in `length`. */
function fits(clue: unknown, length: number): clue is Clue {
  if (!Array.isArray(clue)) return false
  if (!clue.every((run) => Number.isInteger(run) && run > 0)) return false
  const needed = clue.reduce((sum: number, run: number) => sum + run, 0)
  return needed + clue.length - 1 <= length
}

/**
 * What is known about a line once its clue is taken into account, or null if
 * the clue can't be placed on it at all.
 */
function settle(given: unknown, known: readonly Known[]): Known[] | null {
  const length = known.length
  if (!fits(given, length)) return null
  const clue: Clue = given
  const canFill = Array<boolean>(length).fill(false)
  const canEmpty = Array<boolean>(length).fill(false)
  const line = Array<boolean>(length).fill(false)
  let ways = 0

  // Room the runs after `index` need, with a gap before each.
  const room = (index: number) =>
    clue.slice(index).reduce((sum, run) => sum + run + 1, 0)

  function place(index: number, start: number) {
    if (index === clue.length) {
      for (let at = start; at < length; at++) if (known[at] === true) return
      ways += 1
      line.forEach((isFilled, at) => {
        if (isFilled) canFill[at] = true
        else canEmpty[at] = true
      })
      return
    }
    const run = clue[index]
    for (let at = start; at + run + room(index + 1) <= length; at++) {
      // Squares skipped over stay empty, so none of them may be filled.
      if (at > start && known[at - 1] === true) break
      const squares = known.slice(at, at + run)
      if (squares.includes(false) || known[at + run] === true) continue
      line.fill(true, at, at + run)
      place(index + 1, at + run + 1)
      line.fill(false, at, at + run)
    }
  }

  place(0, 0)
  if (ways === 0) return null
  return known.map((each, at) =>
    each !== null ? each : canFill[at] === canEmpty[at] ? null : canFill[at],
  )
}

/**
 * The only grid that fits the clues, if line logic alone can find it.
 * Null if it can't, because the puzzle needs guessing, has several answers
 * or none.
 */
export function solveByLines(clues: Clues, size: number): Grid | null {
  const known: Known[][] = Array.from({ length: size }, () =>
    Array<Known>(size).fill(null),
  )
  let isChanging = true
  while (isChanging) {
    isChanging = false
    for (let index = 0; index < size; index++) {
      const row = settle(clues.rows[index] ?? [], known[index])
      const column = settle(
        clues.columns[index] ?? [],
        known.map((squares) => squares[index]),
      )
      if (!row || !column) return null
      for (let other = 0; other < size; other++) {
        if (known[index][other] !== row[other]) {
          known[index][other] = row[other]
          isChanging = true
        }
        if (known[other][index] === null && column[other] !== null) {
          known[other][index] = column[other]
          isChanging = true
        }
      }
    }
  }
  if (known.some((squares) => squares.includes(null))) return null
  return known.map((squares) =>
    squares.map((isFilled): Mark => (isFilled ? 'filled' : 'empty')),
  )
}
