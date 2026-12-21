import type { Check, Step } from './check.ts'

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
