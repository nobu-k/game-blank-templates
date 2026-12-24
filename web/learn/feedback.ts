/**
 * Saving a step reloads the page. To say what the save changed, the guide
 * keeps a snapshot of each game's results for the next load to compare with.
 */

/** What the guide remembers about a game's results. */
export interface Snapshot {
  /** How many steps from the start pass. */
  finished: number
  /** How many checks of the step after those pass. */
  passed: number
  /** What the learner's function returned in each of that step's checks. */
  results: string[]
}

/** What changed since the last snapshot. Steps count from 0. */
export type Feedback =
  /** Steps `from` up to, not including, `to` pass now. */
  | { kind: 'passed'; from: number; to: number }
  /** Steps that passed before don't any more: `to` is the first of them. */
  | { kind: 'broke'; from: number; to: number }
  /** The same step, with more of its checks passing. */
  | { kind: 'closer'; before: number; passed: number }
  /** The same step, with fewer of its checks passing. */
  | { kind: 'further'; before: number; passed: number }
  /** The same step and checks. `changed`: whether any result is different. */
  | { kind: 'same'; passed: number; changed: boolean }

export function compare(
  before: Snapshot | undefined,
  now: Snapshot,
  steps: number,
): Feedback | undefined {
  if (before === undefined) return undefined
  if (now.finished > before.finished) {
    return { kind: 'passed', from: before.finished, to: now.finished }
  }
  if (now.finished < before.finished) {
    return { kind: 'broke', from: before.finished, to: now.finished }
  }
  if (now.finished === steps) return undefined
  if (now.passed > before.passed) {
    return { kind: 'closer', before: before.passed, passed: now.passed }
  }
  if (now.passed < before.passed) {
    return { kind: 'further', before: before.passed, passed: now.passed }
  }
  const changed =
    now.results.length !== before.results.length ||
    now.results.some((result, index) => result !== before.results[index])
  return { kind: 'same', passed: now.passed, changed }
}

/** A snapshot read back from storage, or undefined if it doesn't look like one. */
export function asSnapshot(value: unknown): Snapshot | undefined {
  if (typeof value !== 'object' || value === null) return undefined
  const { finished, passed, results } = value as Record<string, unknown>
  return typeof finished === 'number' &&
    typeof passed === 'number' &&
    Array.isArray(results) &&
    results.every((result) => typeof result === 'string')
    ? { finished, passed, results }
    : undefined
}
