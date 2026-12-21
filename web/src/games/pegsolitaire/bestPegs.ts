import { load, save } from '../../shared/storage.ts'

const STORAGE_KEY = 'classic-games.pegsolitaire.best'

/** The fewest pegs left at the end of a game, saved earlier, or null. */
export function loadBestPegs(): number | null {
  const stored = load<unknown>(STORAGE_KEY, null)
  return typeof stored === 'number' && Number.isInteger(stored) && stored > 0
    ? stored
    : null
}

export function saveBestPegs(best: number | null): void {
  if (best !== null) save(STORAGE_KEY, best)
}
