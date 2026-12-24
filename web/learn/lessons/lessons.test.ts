import { describe, expect, it } from 'vitest'
import type { Step } from '../check.ts'
import { lessons } from './lessons.ts'
import type { Question } from './lessons.ts'
import { answerOf, bodyOf, CRASH, run } from './run.ts'
import { show } from './show.ts'
import { lessonsForStep } from './uses.ts'

const stepModules = import.meta.glob<{ steps: Step<Record<string, unknown>>[] }>(
  '../*/steps.ts',
  { eager: true },
)
const allSteps = Object.entries(stepModules).flatMap(([path, { steps }]) =>
  steps.map((step) => ({ game: path.split('/')[1], step })),
)

const describeQuestion = (question: Question) =>
  'code' in question ? question.code : `which gives ${question.target}`

describe.each(lessons)('$id', (lesson) => {
  it('has an example that runs', () => {
    expect(run(lesson.example).error).toBeUndefined()
  })

  it('points only at lessons that exist', () => {
    const ids = lessons.map((each) => each.id)
    for (const id of lesson.before ?? []) expect(ids).toContain(id)
  })

  it.each(lesson.questions.map((question) => [describeQuestion(question), question]))(
    '%s',
    (_, question) => {
      expect(new Set(question.choices).size).toBe(question.choices.length)
      if ('code' in question) {
        expect(answerOf(question.code)).toBe(question.choices[0])
        // A line that starts with one of these would join the line before it.
        for (const line of question.code.split('\n')) expect(line).not.toMatch(/^[([`]/)
      } else {
        const [right, ...wrong] = question.choices
        expect(answerOf(right)).toBe(question.target)
        for (const each of wrong) expect(answerOf(each)).not.toBe(question.target)
      }
    },
  )

  it('is offered by at least one step', () => {
    const offered = allSteps.filter(({ game, step }) =>
      lessonsForStep(game, step).includes(lesson),
    )
    expect(offered.length).toBeGreaterThan(0)
  })
})

it('has lessons with different ids', () => {
  const ids = lessons.map((lesson) => lesson.id)
  expect(new Set(ids).size).toBe(ids.length)
})

describe('lessonsForStep', () => {
  const offered = (game: string, name: string) => {
    const found = allSteps.find(
      (each) => each.game === game && each.step.name === name,
    )
    return found ? lessonsForStep(game, found.step).map((lesson) => lesson.id) : []
  }

  it('finds what the finished function uses', () => {
    expect(offered('samegame', 'removeFromColumn')).toEqual(
      expect.arrayContaining(['filter', 'includes', 'arrow']),
    )
    expect(offered('samegame', 'randomColor')).toEqual(
      expect.arrayContaining(['rounding', 'random']),
    )
    expect(offered('lightsout', 'countLit')).toEqual(
      expect.arrayContaining(['flat', 'filter']),
    )
  })

  it('leaves out what the function doesn’t use', () => {
    expect(offered('samegame', 'isRemovable')).not.toContain('map')
    expect(offered('samegame', 'randomColor')).not.toContain('filter')
  })

  it('offers something for most steps', () => {
    const empty = allSteps.filter(({ game, step }) => lessonsForStep(game, step).length === 0)
    expect(empty.length).toBeLessThan(allSteps.length / 10)
  })
})

describe('show', () => {
  it.each([
    ['text', 'hi', "'hi'"],
    ['a quote in text', "it's", "'it\\'s'"],
    ['a number', 3, '3'],
    ['minus zero', -0, '0'],
    ['nothing', undefined, 'undefined'],
    ['a list', [1, 'a', [true]], "[1, 'a', [true]]"],
    ['an empty list', [], '[]'],
    ['a list with holes', Array(2), '[<empty>, <empty>]'],
    ['an object', { col: 1, row: 2 }, '{ col: 1, row: 2 }'],
    ['an empty object', {}, '{}'],
    ['an odd key', { 'a b': 1 }, "{ 'a b': 1 }"],
    ['a set', new Set([1, 2]), 'Set { 1, 2 }'],
    ['a map', new Map([['a', 1]]), "Map { 'a' => 1 }"],
    ['a function', () => 1, 'a function'],
  ])('writes %s', (_, value, expected) => {
    expect(show(value)).toBe(expected)
  })

  it('writes the same list twice, but not a list inside itself', () => {
    const inner = [1]
    expect(show([inner, inner])).toBe('[[1], [1]]')
    const loop: unknown[] = []
    loop.push(loop)
    expect(show(loop)).toBe('[…]')
  })
})

describe('run', () => {
  it('gives the value of the last line', () => {
    expect(run('const a = 2\na * 3')).toEqual({ printed: [], value: '6' })
  })

  it('takes a last expression over several lines', () => {
    expect(run('const xs = [1, 2]\nxs.map(\n  (n) => n * 2,\n)').value).toBe('[2, 4]')
  })

  it('gives undefined when the last line is not a value', () => {
    expect(run('let total = 0\nfor (const n of [1, 2]) total += n').value).toBe('undefined')
  })

  it('collects what console.log prints', () => {
    expect(run("console.log('hi', [1])\nconsole.log(2)").printed).toEqual(['hi [1]', '2'])
  })

  it('reports a crash', () => {
    expect(run('null.x').error).toMatch(/^TypeError/)
    expect(answerOf('null.x')).toBe(CRASH)
  })

  it('reports code it cannot read', () => {
    expect(run('const = 1').error).toMatch(/understand/)
  })

  it('leaves code without a value as it is', () => {
    expect(bodyOf('let a = 1')).toBe('let a = 1')
  })
})
