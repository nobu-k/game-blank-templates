/** Keeps the win streak in the browser's storage. */
import { load, save } from '../../shared/storage.ts'
import type { Streak } from './types.ts'

const STREAK_KEY = 'classic-games.wordguess.streak'

const isCount = (value: unknown): value is number =>
  typeof value === 'number' && Number.isInteger(value) && value >= 0

/** A streak from whatever was stored, or a streak of 0 if it makes no sense. */
export function readStreak(stored: unknown): Streak {
  if (typeof stored !== 'object' || stored === null) {
    return { current: 0, best: 0 }
  }
  const { current, best } = stored as Record<string, unknown>
  const now = isCount(current) ? current : 0
  return { current: now, best: Math.max(now, isCount(best) ? best : 0) }
}

export function loadStreak(): Streak {
  return readStreak(load<unknown>(STREAK_KEY, null))
}

export function saveStreak(streak: Streak): void {
  save(STREAK_KEY, streak)
}
