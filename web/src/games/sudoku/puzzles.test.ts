import { describe, expect, it } from 'vitest'
import { isSolved, setValue, singleCandidate, solve } from './game.ts'
import { gridFrom } from './grids.ts'
import { countSolutions, makePuzzle, rate, searchSize, TARGETS } from './puzzleMaker.ts'
import { PUZZLES } from './puzzles.ts'
import { LEVELS } from './types.ts'
import type { Grid, Level } from './types.ts'

/** The givens of a puzzle are its solution with some cells left empty. */
function expectPuzzle(level: Level, givens: Grid, solution: Grid) {
  const target = TARGETS[level]
  expect(givens).toHaveLength(81)
  expect(isSolved(solution)).toBe(true)
  expect(givens.every((digit, cell) => digit === 0 || digit === solution[cell])).toBe(true)
  expect(countSolutions(givens)).toBe(1)
  expect(rate(givens)).toBe(target.rating)
  const count = givens.filter((digit) => digit !== 0).length
  expect(count).toBeGreaterThanOrEqual(target.givens[0])
  expect(count).toBeLessThanOrEqual(target.givens[1])
  expect(searchSize(givens)).toBeLessThanOrEqual(target.search)
}

describe.each(LEVELS)('the %s puzzles', (level) => {
  const puzzles = PUZZLES[level].map(([givens, solution]) => ({
    givens: gridFrom(givens),
    solution: gridFrom(solution),
  }))

  it('are several, and all different', () => {
    expect(puzzles.length).toBeGreaterThanOrEqual(5)
    expect(new Set(PUZZLES[level].map(([givens]) => givens)).size).toBe(puzzles.length)
  })

  it.each(puzzles.map((puzzle, number) => ({ number, ...puzzle })))(
    'number $number has one solution and needs what the level asks',
    ({ givens, solution }) => {
      expectPuzzle(level, givens, solution)
      // The solver learners write gets there too, and quickly.
      expect(solve(givens)).toEqual(solution)
    },
  )
})

it('lets Hint finish every easy puzzle on its own', () => {
  for (const [givens, solution] of PUZZLES.easy) {
    let grid = gridFrom(givens)
    for (let single = singleCandidate(grid); single; single = singleCandidate(grid)) {
      grid = setValue(grid, single.cell, single.digit)
    }
    expect(grid).toEqual(gridFrom(solution))
  }
})

it('makes new puzzles that pass the same tests', () => {
  let seed = 2024
  const random = () => {
    seed = (seed * 16807) % 2147483647
    return (seed - 1) / 2147483646
  }
  for (const level of LEVELS) {
    let made = null
    for (let tries = 0; tries < 200 && !made; tries++) made = makePuzzle(level, random)
    expect(made).not.toBeNull()
    expectPuzzle(level, gridFrom(made!.givens), gridFrom(made!.solution))
  }
})
