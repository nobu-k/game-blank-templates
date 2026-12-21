import { load, save } from '../../shared/storage.ts'

const STORAGE_KEY = 'classic-games.fivedice.best'

/** The best total from whatever was stored, or 0. */
export function readBest(stored: unknown): number {
  return typeof stored === 'number' && Number.isFinite(stored) && stored > 0
    ? Math.floor(stored)
    : 0
}

export function loadBest(): number {
  return readBest(load<unknown>(STORAGE_KEY, null))
}

export function saveBest(best: number): void {
  // A step that isn't finished yet can give odd numbers: keep the last good one.
  if (Number.isFinite(best)) save(STORAGE_KEY, best)
}
