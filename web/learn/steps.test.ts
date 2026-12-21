import { describe, expect, it } from 'vitest'
import type { Step } from './check.ts'

// Runs every game's checks on the finished functions in src/games/<game>/game.ts,
// so this passes no matter how far a learner has got in learn/.
const stepModules = import.meta.glob<{ steps: Step<Record<string, unknown>>[] }>(
  './*/steps.ts',
  { eager: true },
)
const solutions = import.meta.glob<Record<string, unknown>>(
  '../src/games/*/game.ts',
  { eager: true },
)

describe.each(Object.entries(stepModules))('%s', (path, { steps }) => {
  const id = path.split('/')[1]
  const solution = solutions[`../src/games/${id}/game.ts`]

  describe.each(steps)('$name', ({ checks }) => {
    it.each(checks(solution))('$call is $expected', ({ run, expected }) => {
      expect(run()).toBe(expected)
    })
  })

  it('has one step for every function in game.ts, and a file for each', () => {
    expect(steps.map((step) => step.name).sort()).toEqual(
      Object.keys(solution).sort(),
    )
    const files = Object.keys(import.meta.glob('./*/step*.ts'))
    for (const step of steps) expect(files).toContain(`./${id}/${step.file}`)
  })
})
