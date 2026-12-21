import { describe, expect, it } from 'vitest'
import { findGap, isSolved, slide, canSlide } from './game.ts'
import {
  countMoves,
  createTiles,
  gameReducer,
  solvedTiles,
  startGame,
} from './gameState.ts'
import { draw, isComplete, isSolvable, puzzleFrom } from './testPuzzles.ts'
import type { Size, Tiles } from './types.ts'

const noBest = { 3: null, 4: null }

/** Always the same series of numbers from 0 up to 1. */
function fixedRandom(seed: number): () => number {
  return () => {
    seed = (seed * 16807) % 2147483647
    return (seed - 1) / 2147483646
  }
}

/** The fewest single slides that solve a 3 × 3 puzzle, as indexes to click. */
function solveSmall(start: Tiles): number[] {
  const goal = solvedTiles(3).join()
  const cameFrom = new Map<string, { from: string; index: number } | null>([
    [start.join(), null],
  ])
  let frontier = [start]
  while (frontier.length > 0 && !cameFrom.has(goal)) {
    const next: Tiles[] = []
    for (const tiles of frontier) {
      for (let index = 0; index < 9; index++) {
        if (!canSlide(tiles, index, 3)) continue
        const after = slide(tiles, index)
        if (cameFrom.has(after.join())) continue
        cameFrom.set(after.join(), { from: tiles.join(), index })
        next.push(after)
      }
    }
    frontier = next
  }
  const path: number[] = []
  for (let step = cameFrom.get(goal); step; step = cameFrom.get(step.from)) {
    path.unshift(step.index)
  }
  return path
}

describe('createTiles', () => {
  it.each([3, 4] as Size[])('shuffles a puzzle %i tiles wide that can be solved', (size) => {
    for (let seed = 1; seed <= 20; seed++) {
      const tiles = createTiles(size, fixedRandom(seed))
      expect(tiles).toHaveLength(size * size)
      expect(isComplete(tiles)).toBe(true)
      expect(isSolvable(tiles, size)).toBe(true)
      expect(isSolved(tiles)).toBe(false)
    }
  })
})

describe('countMoves', () => {
  it('counts every tile that slid, but not the gap', () => {
    const start = puzzleFrom('1 2 3 4 . 5 6 7 8')
    expect(countMoves(start, start)).toBe(0)
    expect(countMoves(start, puzzleFrom('1 2 3 4 5 . 6 7 8'))).toBe(1)
    expect(countMoves(start, puzzleFrom('1 . 3 4 2 5 6 7 8'))).toBe(1)
    const line = puzzleFrom('. 1 2 3 4 5 6 7 8')
    expect(countMoves(line, puzzleFrom('1 2 . 3 4 5 6 7 8'))).toBe(2)
  })
})

describe('gameReducer', () => {
  const oneLeft = puzzleFrom('1 2 3 4 5 6 7 . 8')

  it('slides whole lines, counts each tile and starts the clock', () => {
    const start = startGame(3, puzzleFrom('. 1 2 3 4 5 6 7 8'), noBest)
    const next = gameReducer(start, { type: 'slide', index: 2, now: 5000 })
    expect(draw(next.tiles, 3)).toBe('1 2 .\n3 4 5\n6 7 8')
    expect(next.moves).toBe(2)
    expect(next.startedAt).toBe(5000)
    expect(next.previous).toBe(start.tiles)

    const later = gameReducer(next, { type: 'slide', index: 5, now: 9000 })
    expect(later.moves).toBe(3)
    expect(later.startedAt).toBe(5000)
  })

  it('ignores clicks on tiles that can’t move, and on the gap', () => {
    const start = startGame(3, puzzleFrom('1 2 3 4 . 5 6 7 8'), noBest)
    expect(gameReducer(start, { type: 'slide', index: 0, now: 1 })).toBe(start)
    expect(gameReducer(start, { type: 'slide', index: 4, now: 1 })).toBe(start)
  })

  it('stops the clock and records the fewest moves when solved', () => {
    const start = startGame(3, oneLeft, noBest)
    const won = gameReducer(start, { type: 'slide', index: 8, now: 7000 })
    expect(won.solvedAt).toBe(7000)
    expect(won.isRecord).toBe(true)
    expect(won.best).toEqual({ 3: 1, 4: null })
    expect(gameReducer(won, { type: 'slide', index: 7, now: 8000 })).toBe(won)
  })

  it('keeps a better best', () => {
    const start = startGame(3, puzzleFrom('1 2 3 4 5 6 . 7 8'), { 3: 1, 4: 50 })
    const won = gameReducer(start, { type: 'slide', index: 8, now: 1 })
    expect(won.solvedAt).toBe(1)
    expect(won.isRecord).toBe(false)
    expect(won.best).toEqual({ 3: 1, 4: 50 })
  })

  it('doesn’t count a puzzle that started out solved', () => {
    const start = startGame(3, solvedTiles(3), noBest)
    expect(start.startedSolved).toBe(true)
    const out = gameReducer(start, { type: 'slide', index: 7, now: 1 })
    const back = gameReducer(out, { type: 'slide', index: 8, now: 2 })
    expect(back.solvedAt).toBe(2)
    expect(back.isRecord).toBe(false)
    expect(back.best).toEqual(noBest)
  })

  it('restarts from the same tiles and starts new games keeping the best', () => {
    const start = startGame(3, oneLeft, { 3: 9, 4: null })
    const moved = gameReducer(start, { type: 'slide', index: 6, now: 1 })
    const restarted = gameReducer(moved, { type: 'restart' })
    expect(restarted).toEqual(start)

    const fresh = gameReducer(moved, { type: 'new', size: 4, tiles: solvedTiles(4) })
    expect(fresh.size).toBe(4)
    expect(fresh.moves).toBe(0)
    expect(fresh.best).toEqual({ 3: 9, 4: null })
  })

  it('plays a shuffled 8 Puzzle through to the end', () => {
    let state = startGame(3, createTiles(3, fixedRandom(42)), noBest)
    const path = solveSmall(state.tiles)
    path.forEach((index, move) => {
      expect(state.solvedAt).toBe(null)
      expect(findGap(state.tiles)).not.toBe(index)
      state = gameReducer(state, { type: 'slide', index, now: 1000 * (move + 1) })
    })
    expect(state.moves).toBe(path.length)
    expect(state.solvedAt).toBe(1000 * path.length)
    expect(state.best[3]).toBe(path.length)
  })
})
