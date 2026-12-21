import { describe, expect, it } from 'vitest'
import type { Step } from './check.ts'

// For people adding games, not for learners: every step file in learn/ must
// still hold its starter, and every starter must fail at least one check, so
// each step has something to fix. Run with `npm run check:starters`. This
// fails, as it should, once a learner has solved a step.
const stepModules = import.meta.glob<{ steps: Step<Record<string, unknown>>[] }>(
  './*/steps.ts',
  { eager: true },
)
const learnerCode = import.meta.glob<Record<string, unknown>>('./*/game.ts', {
  eager: true,
})

function passes(run: () => string, expected: string): boolean {
  try {
    return run() === expected
  } catch {
    return false
  }
}

describe.each(Object.entries(stepModules))('%s', (path, { steps }) => {
  const id = path.split('/')[1]
  const learner = learnerCode[`./${id}/game.ts`]

  it.each(steps)('$name starts out failing a check', ({ checks }) => {
    const results = checks(learner).map(({ run, expected }) =>
      passes(run, expected),
    )
    expect(results).toContain(false)
  })
})
