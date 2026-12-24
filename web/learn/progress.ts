import type { Check, Step } from './check.ts'
import { asSnapshot, compare } from './feedback.ts'
import type { Feedback, Snapshot } from './feedback.ts'

export interface CheckResult extends Check {
  got: string
  passed: boolean
}

type AnyStep = Step<Record<string, unknown>>

export interface StepResult extends Omit<AnyStep, 'checks'> {
  checks: CheckResult[]
}

export interface Progress {
  steps: StepResult[]
  /** How many steps from the start pass all their checks. */
  finished: number
}

const stepModules = import.meta.glob<{ steps: AnyStep[] }>('./*/steps.ts', {
  eager: true,
})
const learnerModules = import.meta.glob<Record<string, unknown>>('./*/game.ts', {
  eager: true,
})

function runCheck(check: Check): CheckResult {
  let got: string
  try {
    got = check.run()
  } catch (error) {
    got = String(error)
  }
  return { ...check, got, passed: got === check.expected }
}

function measure(id: string): Progress {
  const { steps } = stepModules[`./${id}/steps.ts`]
  const learner = learnerModules[`./${id}/game.ts`]
  const results = steps.map((step) => ({
    ...step,
    checks: step.checks(learner).map(runCheck),
  }))
  const firstUnfinished = results.findIndex((step) =>
    step.checks.some((check) => !check.passed),
  )
  return {
    steps: results,
    finished: firstUnfinished === -1 ? results.length : firstUnfinished,
  }
}

// Saving a step reloads the page, so measuring once is enough.
export const progress: Record<string, Progress> = Object.fromEntries(
  Object.keys(stepModules).map((path) => {
    const id = path.split('/')[1]
    return [id, measure(id)]
  }),
)

/** When this page checked everyone's code. */
export const checkedAt = new Date()

function snapshotOf({ steps, finished }: Progress): Snapshot {
  const checks = steps[finished]?.checks ?? []
  return {
    finished,
    passed: checks.filter((check) => check.passed).length,
    results: checks.map((check) => check.got),
  }
}

/** Compares with what the page saw before it reloaded, and remembers this. */
function changeSince(id: string, now: Progress): Feedback | undefined {
  const key = `learn-results:${id}`
  try {
    const before = asSnapshot(JSON.parse(sessionStorage.getItem(key) ?? 'null'))
    const snapshot = snapshotOf(now)
    sessionStorage.setItem(key, JSON.stringify(snapshot))
    return compare(before, snapshot, now.steps.length)
  } catch {
    return undefined
  }
}

const changes = Object.fromEntries(
  Object.entries(progress).map(([id, each]) => [id, changeSince(id, each)]),
)
// A save reloads the page of the game being worked on.
const loadedOn = decodeURIComponent(location.hash.slice(1))
const told = new Set<string>()

/** What the last save changed in a game, until the guide has told it. */
export function newsFor(id: string): Feedback | undefined {
  return id === loadedOn && !told.has(id) ? changes[id] : undefined
}

export function markTold(id: string) {
  told.add(id)
}
