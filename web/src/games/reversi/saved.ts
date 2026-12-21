/** Keeps the chosen options in the browser's storage. */
import { load, save } from '../../shared/storage.ts'
import { LEVELS } from './types.ts'
import type { Options } from './types.ts'

const OPTIONS_KEY = 'classic-games.reversi.options'

export const DEFAULT_OPTIONS: Options = { players: 1, level: 'medium' }

export function loadOptions(): Options {
  const stored = load<unknown>(OPTIONS_KEY, null)
  if (typeof stored !== 'object' || stored === null) return DEFAULT_OPTIONS
  const { players, level } = stored as Record<string, unknown>
  return {
    players: players === 2 ? 2 : 1,
    level: LEVELS.find((each) => each === level) ?? DEFAULT_OPTIONS.level,
  }
}

export function saveOptions(options: Options): void {
  save(OPTIONS_KEY, options)
}
