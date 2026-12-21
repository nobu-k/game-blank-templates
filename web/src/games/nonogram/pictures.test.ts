import { describe, expect, it } from 'vitest'
import { isSolved } from './game.ts'
import { cluesFor, randomPuzzle } from './gameState.ts'
import { draw, gridFrom } from './grids.ts'
import { PICTURES } from './pictures.ts'
import { randomFrom } from './random.ts'
import { solveByLines } from './solver.ts'
import { SIZES } from './types.ts'

describe.each(SIZES)('the %i × %i pictures', (size) => {
  const pictures = PICTURES[size]

  it('are several, all different, and the right size', () => {
    expect(pictures.length).toBeGreaterThanOrEqual(5)
    expect(new Set(pictures.map(({ grid }) => draw(grid))).size).toBe(
      pictures.length,
    )
    for (const { grid } of pictures) {
      expect(grid).toHaveLength(size)
      for (const line of grid) expect(line).toHaveLength(size)
      expect(grid.flat().every((mark) => mark !== 'crossed')).toBe(true)
    }
  })

  it.each(pictures.map(({ name, grid }) => ({ name, grid })))(
    '$name has one answer that line logic finds',
    ({ grid }) => {
      const clues = cluesFor(grid)
      expect(isSolved(grid, clues)).toBe(true)
      expect(solveByLines(clues, size)).toEqual(grid)
    },
  )
})

describe('solveByLines', () => {
  it('gives up on clues that fit more than one grid', () => {
    const clues = { rows: [[1], [1]], columns: [[1], [1]] }
    expect(solveByLines(clues, 2)).toBeNull()
  })

  it('gives up on clues that fit no grid, or are no clues at all', () => {
    expect(solveByLines({ rows: [[3], []], columns: [[1], [1]] }, 2)).toBeNull()
    const tooMany = { rows: [[1], [1]], columns: [[2], [2]] }
    expect(solveByLines(tooMany, 2)).toBeNull()
    const nonsense = { rows: [[0], [-1]], columns: [[1.5], [Number.NaN]] }
    expect(solveByLines(nonsense, 2)).toBeNull()
  })
})

describe('randomPuzzle', () => {
  it.each(SIZES)('makes %i × %i puzzles that need no guessing', (size) => {
    for (let seed = 1; seed <= 20; seed++) {
      const picture = randomPuzzle(size, randomFrom(seed))
      expect(picture).toHaveLength(size)
      expect(solveByLines(cluesFor(picture), size)).toEqual(picture)
    }
  })

  it('makes the same puzzle from the same seed', () => {
    expect(randomPuzzle(10, randomFrom(7))).toEqual(
      randomPuzzle(10, randomFrom(7)),
    )
  })

  it('settles for a picture that needs guessing, rather than try forever', () => {
    // Every try is the same diagonal, whose clues fit the other one too.
    let calls = 0
    const random = () => [0, 0.99, 0.99, 0][calls++ % 4]
    expect(randomPuzzle(2, random)).toEqual(gridFrom('# .\n. #'))
    expect(calls).toBe(4 * 40)
  })
})
