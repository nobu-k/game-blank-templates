import { describe, expect, it } from 'vitest'
import * as solutions from '../src/game.ts'
import { steps } from './steps.ts'

// Runs the learner's checks on the finished functions in src/game.ts, so this
// passes no matter how far the steps in this folder are.
describe.each(steps)('$name', ({ checks }) => {
  it.each(checks(solutions))('$call is $expected', ({ run, expected }) => {
    expect(run()).toBe(expected)
  })
})

it('has a step for every function in src/game.ts', () => {
  expect(steps.map((step) => step.name).sort()).toEqual(
    Object.keys(solutions).sort(),
  )
})
