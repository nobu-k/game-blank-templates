import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestTimes, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.nonogram.best'

export function loadBestTimes(): BestTimes {
  const best: Partial<Record<Size, number>> = {}
  const stored = load<unknown>(STORAGE_KEY, null)
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const seconds = (stored as Record<string, unknown>)[size]
      if (Number.isInteger(seconds) && (seconds as number) >= 0) {
        best[size] = seconds as number
      }
    }
  }
  return best
}

export function saveBestTimes(best: BestTimes): void {
  save(STORAGE_KEY, best)
}
