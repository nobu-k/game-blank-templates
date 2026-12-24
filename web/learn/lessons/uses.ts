import { lessons } from './lessons.ts'
import type { Lesson } from './lessons.ts'

// The finished code of every game, as text, to see what each function uses.
const solutions = import.meta.glob<string>('../../src/games/*/game.ts', {
  query: '?raw',
  import: 'default',
  eager: true,
})

export interface FunctionSource {
  /** From `export function` to the brace that opens the body. */
  signature: string
  body: string
}

/** The function called `name` in the text of a game.ts. */
export function functionSource(
  source: string,
  name: string,
): FunctionSource | undefined {
  const start = source.search(new RegExp(`^export function ${name}\\b`, 'm'))
  if (start === -1) return undefined
  const rest = source.slice(start)
  // It ends where the next thing at the top level of the file begins.
  const end = rest
    .slice(1)
    .search(/^(export |\/\*\*|function |const |let |type |interface )/m)
  const text = end === -1 ? rest : rest.slice(0, end + 1)
  const open = text.search(/\{\n/)
  return open === -1
    ? { signature: text, body: '' }
    : { signature: text.slice(0, open), body: text.slice(open) }
}

/** The lessons about what a function uses, or what its hint mentions. */
export function lessonsFor(
  source: FunctionSource | undefined,
  hint: string,
): Lesson[] {
  return lessons.filter(
    (lesson) =>
      (source !== undefined &&
        (lesson.code.test(source.body) ||
          (lesson.signature?.test(source.signature) ?? false))) ||
      (lesson.hint?.test(hint) ?? false),
  )
}

/** The lessons that help with one step of a game. */
export function lessonsForStep(
  game: string,
  step: { name: string; hint: string },
): Lesson[] {
  const source = solutions[`../../src/games/${game}/game.ts`]
  return lessonsFor(
    source === undefined ? undefined : functionSource(source, step.name),
    step.hint,
  )
}
