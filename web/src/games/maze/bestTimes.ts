import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestTimes, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.maze.best'

export function loadBestTimes(): BestTimes {
  const best: Record<Size, number | null> = {
    small: null,
    medium: null,
    large: null,
  }
  const stored = load<unknown>(STORAGE_KEY, null)
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const seconds = (stored as Record<string, unknown>)[size]
      if (typeof seconds === 'number' && seconds > 0) best[size] = seconds
    }
  }
  return best
}

export function saveBestTimes(best: BestTimes): void {
  save(STORAGE_KEY, best)
}
