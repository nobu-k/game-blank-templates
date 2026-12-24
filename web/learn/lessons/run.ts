import { show } from './show.ts'

/** What running a piece of code gave. */
export interface Outcome {
  /** What console.log printed, one entry per call. */
  printed: string[]
  /** The value of the last line, as show() writes it. */
  value?: string
  /** What went wrong, if it didn't run to the end. */
  error?: string
}

/** How the quizzes write an answer that is a crash. */
export const CRASH = 'an error'

/**
 * The code as a function body that returns the value of its last line. The
 * last line may be a long expression spread over several lines, so this tries
 * longer and longer endings until one is a whole expression.
 */
export function bodyOf(code: string): string {
  const lines = code.replace(/\s+$/, '').split('\n')
  for (let start = lines.length - 1; start >= 0; start--) {
    const ending = lines.slice(start).join('\n').replace(/;\s*$/, '')
    if (/^\s*(const|let|var|if|for|while|function|return|class)\b/.test(ending)) continue
    const body = [...lines.slice(0, start), `return (\n${ending}\n)`].join('\n')
    try {
      new Function('console', body)
      return body
    } catch {
      // Not a whole expression: try a longer ending.
    }
  }
  return code
}

/** Runs the code and says what it gave. Doesn't stop a loop that never ends. */
export function run(code: string): Outcome {
  const printed: string[] = []
  const fakeConsole = {
    log: (...values: unknown[]) =>
      printed.push(values.map((each) => (typeof each === 'string' ? each : show(each))).join(' ')),
  }
  let compiled: (console: typeof fakeConsole) => unknown
  try {
    compiled = new Function('console', bodyOf(code)) as typeof compiled
  } catch (error) {
    return { printed, error: `This isn't JavaScript the computer understands: ${message(error)}` }
  }
  try {
    return { printed, value: show(compiled(fakeConsole)) }
  } catch (error) {
    return { printed, error: `${error instanceof Error ? error.name : 'Error'}: ${message(error)}` }
  }
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

/** The answer a quiz expects for this code: its value, or CRASH. */
export function answerOf(code: string): string {
  const { value, error } = run(code)
  return error === undefined ? (value ?? 'undefined') : CRASH
}
