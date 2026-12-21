import { load, save } from '../../shared/storage.ts'
import { DEFAULT_SIZE, SIZES } from './types.ts'
import type { BestMoves, Size } from './types.ts'

const BEST_KEY = 'classic-games.towers.best'
const SIZE_KEY = 'classic-games.towers.size'

/** The fewest moves saved earlier for each number of discs, if any. */
export function loadBest(): BestMoves {
  const stored = load<unknown>(BEST_KEY, {})
  const best: Partial<Record<Size, number>> = {}
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const moves = (stored as Record<string, unknown>)[size]
      if (typeof moves === 'number' && Number.isInteger(moves) && moves > 0) {
        best[size] = moves
      }
    }
  }
  return best
}

export function saveBest(best: BestMoves): void {
  save(BEST_KEY, best)
}

/** The number of discs picked last time. */
export function loadSize(): Size {
  const stored = load<unknown>(SIZE_KEY, DEFAULT_SIZE)
  return SIZES.find((size) => size === stored) ?? DEFAULT_SIZE
}

export function saveSize(size: Size): void {
  save(SIZE_KEY, size)
}
