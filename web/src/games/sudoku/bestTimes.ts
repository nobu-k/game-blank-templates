import { load, save } from '../../shared/storage.ts'
import { LEVELS } from './types.ts'
import type { BestTimes, Level } from './types.ts'

const STORAGE_KEY = 'classic-games.sudoku.best'

export function loadBestTimes(): BestTimes {
  const best: Record<Level, number | null> = { easy: null, medium: null, hard: null }
  const stored = load<unknown>(STORAGE_KEY, null)
  if (typeof stored === 'object' && stored !== null) {
    for (const level of LEVELS) {
      const seconds = (stored as Record<string, unknown>)[level]
      if (Number.isInteger(seconds) && (seconds as number) >= 0) {
        best[level] = seconds as number
      }
    }
  }
  return best
}

export function saveBestTimes(best: BestTimes): void {
  save(STORAGE_KEY, best)
}
