/** Keeps the tally and the chosen options in the browser's storage. */
import { load, save } from '../../shared/storage.ts'
import { LEVELS } from './types.ts'
import type { Opponent, Options, Score, Tally } from './types.ts'

const TALLY_KEY = 'classic-games.fourinarow.tally'
const OPTIONS_KEY = 'classic-games.fourinarow.options'

const OPPONENTS: readonly Opponent[] = [...LEVELS, 'friend']
const DEFAULT_OPTIONS: Options = { players: 1, level: 'medium' }

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

function count(value: unknown): number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0
    ? value
    : 0
}

function readScore(value: unknown): Score {
  if (!isObject(value)) return { red: 0, yellow: 0, draws: 0 }
  return {
    red: count(value.red),
    yellow: count(value.yellow),
    draws: count(value.draws),
  }
}

export function loadTally(): Tally {
  const stored = load<unknown>(TALLY_KEY, null)
  const tally = Object.fromEntries(
    OPPONENTS.map((opponent) => [
      opponent,
      readScore(isObject(stored) ? stored[opponent] : null),
    ]),
  )
  return tally as Record<Opponent, Score>
}

export function saveTally(tally: Tally): void {
  save(TALLY_KEY, tally)
}

export function loadOptions(): Options {
  const stored = load<unknown>(OPTIONS_KEY, null)
  if (!isObject(stored)) return DEFAULT_OPTIONS
  const { players, level } = stored
  return {
    players: players === 2 ? 2 : 1,
    level: LEVELS.find((each) => each === level) ?? DEFAULT_OPTIONS.level,
  }
}

export function saveOptions(options: Options): void {
  save(OPTIONS_KEY, options)
}
