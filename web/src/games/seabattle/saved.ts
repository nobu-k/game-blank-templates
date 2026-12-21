/** Keeps the tally and the chosen level in the browser's storage. */
import { load, save } from '../../shared/storage.ts'
import { LEVELS } from './types.ts'
import type { Level, Score, Tally } from './types.ts'

const TALLY_KEY = 'classic-games.seabattle.tally'
const LEVEL_KEY = 'classic-games.seabattle.level'

const DEFAULT_LEVEL: Level = 'hard'

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

function count(value: unknown): number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0
    ? value
    : 0
}

function readScore(value: unknown): Score {
  if (!isObject(value)) return { wins: 0, losses: 0 }
  return { wins: count(value.wins), losses: count(value.losses) }
}

export function loadTally(): Tally {
  const stored = load<unknown>(TALLY_KEY, null)
  const tally = Object.fromEntries(
    LEVELS.map((level) => [
      level,
      readScore(isObject(stored) ? stored[level] : null),
    ]),
  )
  return tally as Record<Level, Score>
}

export function saveTally(tally: Tally): void {
  save(TALLY_KEY, tally)
}

export function loadLevel(): Level {
  const stored = load<unknown>(LEVEL_KEY, null)
  return LEVELS.find((level) => level === stored) ?? DEFAULT_LEVEL
}

export function saveLevel(level: Level): void {
  save(LEVEL_KEY, level)
}
