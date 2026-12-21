import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestMoves, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.flood.best'

/** The best results saved earlier, leaving out anything that isn't one. */
export function loadBestMoves(): BestMoves {
  const stored = load<unknown>(STORAGE_KEY, {})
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

export function saveBestMoves(best: BestMoves): void {
  save(STORAGE_KEY, best)
}
