import { load, save } from '../../shared/storage.ts'
import { COLOR_COUNTS } from './types.ts'
import type { BestScores } from './types.ts'

const STORAGE_KEY = 'classic-games.samegame.best'

export function loadBestScores(): BestScores {
  const stored = load<unknown>(STORAGE_KEY, {})
  const best = { 3: 0, 4: 0, 5: 0 }
  if (typeof stored === 'object' && stored !== null) {
    for (const colors of COLOR_COUNTS) {
      const score = (stored as Record<string, unknown>)[colors]
      if (typeof score === 'number' && score > 0) best[colors] = score
    }
  }
  return best
}

export function saveBestScores(best: BestScores): void {
  save(STORAGE_KEY, best)
}
