import { load, save } from '../../shared/storage.ts'
import { START_CHIPS } from './types.ts'

const STORAGE_KEY = 'classic-games.twentyone.best'

/** The most chips from whatever was stored. You always start with START_CHIPS. */
export function readBest(stored: unknown): number {
  return typeof stored === 'number' && Number.isFinite(stored)
    ? Math.max(START_CHIPS, Math.floor(stored))
    : START_CHIPS
}

export function loadBest(): number {
  return readBest(load<unknown>(STORAGE_KEY, null))
}

export function saveBest(best: number): void {
  // A step that isn't finished yet can give odd numbers: keep the last good one.
  if (Number.isFinite(best)) save(STORAGE_KEY, best)
}
