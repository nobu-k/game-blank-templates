import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestMoves, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.fifteen.best'

export function loadBestMoves(): BestMoves {
  const best: Record<Size, number | null> = { 3: null, 4: null }
  const stored = load<unknown>(STORAGE_KEY, null)
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const moves = (stored as Record<string, unknown>)[size]
      if (Number.isInteger(moves) && (moves as number) > 0) {
        best[size] = moves as number
      }
    }
  }
  return best
}

export function saveBestMoves(best: BestMoves): void {
  save(STORAGE_KEY, best)
}
