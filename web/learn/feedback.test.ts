import { describe, expect, it } from 'vitest'
import { asSnapshot, compare } from './feedback.ts'

const at = (finished: number, passed: number, results = ['a', 'b']) => ({
  finished,
  passed,
  results,
})

describe('compare', () => {
  it('says nothing the first time', () => {
    expect(compare(undefined, at(2, 1), 5)).toBeUndefined()
  })

  it('tells which steps pass now', () => {
    expect(compare(at(2, 1), at(3, 0), 5)).toEqual({ kind: 'passed', from: 2, to: 3 })
    expect(compare(at(2, 1), at(5, 0), 5)).toEqual({ kind: 'passed', from: 2, to: 5 })
  })

  it('tells when a step that passed fails again', () => {
    expect(compare(at(3, 0), at(1, 2), 5)).toEqual({ kind: 'broke', from: 3, to: 1 })
  })

  it('counts the checks of the same step', () => {
    expect(compare(at(2, 1), at(2, 3), 5)).toEqual({ kind: 'closer', before: 1, passed: 3 })
    expect(compare(at(2, 3), at(2, 0), 5)).toEqual({ kind: 'further', before: 3, passed: 0 })
  })

  it('tells whether the results changed at all', () => {
    expect(compare(at(2, 1), at(2, 1), 5)).toEqual({ kind: 'same', passed: 1, changed: false })
    expect(compare(at(2, 1), at(2, 1, ['a', 'c']), 5)).toEqual({
      kind: 'same',
      passed: 1,
      changed: true,
    })
  })

  it('says nothing more once every step passes', () => {
    expect(compare(at(5, 0, []), at(5, 0, []), 5)).toBeUndefined()
  })
})

describe('asSnapshot', () => {
  it('takes a snapshot', () => {
    expect(asSnapshot(at(1, 2))).toEqual(at(1, 2))
  })

  it.each([null, 3, 'text', { finished: 1 }, { finished: 1, passed: 0, results: [1] }])(
    'turns down %j',
    (value) => {
      expect(asSnapshot(value)).toBeUndefined()
    },
  )
})
