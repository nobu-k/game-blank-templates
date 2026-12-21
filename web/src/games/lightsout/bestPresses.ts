import { load, save } from '../../shared/storage.ts'
import { SIZES } from './types.ts'
import type { BestPresses, Size } from './types.ts'

const STORAGE_KEY = 'classic-games.lightsout.best'

/** The best results saved earlier, leaving out anything that isn't one. */
export function loadBestPresses(): BestPresses {
  const stored = load<unknown>(STORAGE_KEY, {})
  const best: Partial<Record<Size, number>> = {}
  if (typeof stored === 'object' && stored !== null) {
    for (const size of SIZES) {
      const presses = (stored as Record<string, unknown>)[size]
      if (typeof presses === 'number' && Number.isInteger(presses)) {
        if (presses > 0) best[size] = presses
      }
    }
  }
  return best
}

export function saveBestPresses(best: BestPresses): void {
  save(STORAGE_KEY, best)
}
