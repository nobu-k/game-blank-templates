import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestScores, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.memory.best'

/** Best scores from whatever was stored, keeping only sensible numbers. */
export function readBestScores(stored: unknown): BestScores {
  const best: Record<Size, number | null> = { 4: null, 6: null }
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const turns = (stored as Record<string, unknown>)[size]
      if (typeof turns === 'number' && Number.isInteger(turns) && turns > 0) {
        best[size] = turns
      }
    }
  }
  return best
}

export function loadBestScores(): BestScores {
  return readBestScores(load<unknown>(STORAGE_KEY, null))
}

export function saveBestScores(best: BestScores): void {
  save(STORAGE_KEY, best)
}
