/**
 * The logic of Towers as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Move, Peg, Pegs } from './types.ts'

/** The pegs at the start: all discs on the left peg, largest at the bottom. */
export function startPegs(size: number): Pegs {
  const tower: number[] = []
  for (let disc = size; disc >= 1; disc--) {
    tower.push(disc)
  }
  return [tower, [], []]
}

/** The disc on top of `peg`, or 0 when the peg is empty. */
export function topDisc(peg: Peg): number {
  if (peg.length === 0) return 0
  return peg[peg.length - 1]
}

/** New pegs, with the top disc of peg `from` moved on top of peg `to`. */
export function move(pegs: Pegs, from: number, to: number): Pegs {
  const disc = topDisc(pegs[from])
  return pegs.map((peg, index) => {
    if (index === from) return peg.slice(0, -1)
    if (index === to) return [...peg, disc]
    return peg
  })
}

/**
 * Whether the top disc of peg `from` may go on peg `to`: onto an empty peg,
 * or onto a larger disc.
 */
export function canMove(pegs: Pegs, from: number, to: number): boolean {
  const disc = topDisc(pegs[from])
  const below = topDisc(pegs[to])
  if (disc === 0) return false
  return below === 0 || disc < below
}

/** Whether all `size` discs are on the right peg. */
export function isSolved(pegs: Pegs, size: number): boolean {
  return pegs[2].length === size
}

/** The fewest moves that take a tower of `size` discs to another peg. */
export function fewestMoves(size: number): number {
  return 2 ** size - 1
}

/** The peg that is neither `from` nor `to`. */
export function spareOf(from: number, to: number): number {
  return 3 - from - to
}

/** The moves that take a tower of `size` discs from peg `from` to peg `to`. */
export function solve(size: number, from: number, to: number): Move[] {
  if (size === 0) return []
  const spare = spareOf(from, to)
  return [
    ...solve(size - 1, from, spare),
    { from, to },
    ...solve(size - 1, spare, to),
  ]
}

/** A word or two about a game that got the tower across in `moves` moves. */
export function rating(moves: number, size: number): string {
  const fewest = fewestMoves(size)
  if (moves <= fewest) return 'Perfect!'
  if (moves <= fewest * 1.5) return 'Very good'
  if (moves <= fewest * 2) return 'Good'
  return 'Solved'
}
