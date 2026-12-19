import { COLOR_COUNTS } from './game.ts'
import type { BestScores } from './gameState.ts'

const STORAGE_KEY = 'samegame.best'

export function loadBestScores(): BestScores {
  const best = { 3: 0, 4: 0, 5: 0 }
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}')
    if (typeof stored === 'object' && stored !== null) {
      for (const colors of COLOR_COUNTS) {
        const score = (stored as Record<string, unknown>)[colors]
        if (typeof score === 'number' && score > 0) best[colors] = score
      }
    }
  } catch {
    // Storage is blocked or holds something unreadable: start from zero.
  }
  return best
}

export function saveBestScores(best: BestScores): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(best))
  } catch {
    // Storage is blocked or full: best scores last until the page closes.
  }
}
