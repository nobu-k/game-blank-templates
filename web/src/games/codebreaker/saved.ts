/** Keeps the best score and the chosen option in the browser's storage. */
import { load, save } from '../../shared/storage.ts'
import { MAX_GUESSES } from './types.ts'

const BEST_KEY = 'classic-games.codebreaker.best'
const COUNT_KEY = 'classic-games.codebreaker.showPossible'

/** A best score from whatever was stored: a whole number of guesses, or null. */
export function readBest(stored: unknown): number | null {
  return typeof stored === 'number' &&
    Number.isInteger(stored) &&
    stored >= 1 &&
    stored <= MAX_GUESSES
    ? stored
    : null
}

export function loadBest(): number | null {
  return readBest(load<unknown>(BEST_KEY, null))
}

export function saveBest(best: number | null): void {
  save(BEST_KEY, best)
}

/** Whether to show how many codes are still possible. Off unless chosen. */
export function loadShowPossible(): boolean {
  return load<unknown>(COUNT_KEY, false) === true
}

export function saveShowPossible(show: boolean): void {
  save(COUNT_KEY, show)
}
