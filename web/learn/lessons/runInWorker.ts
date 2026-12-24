import type { Outcome } from './run.ts'

/**
 * Runs code in a worker, away from the page, so that a loop that never ends
 * can be stopped instead of freezing everything.
 */
export function runInWorker(code: string, timeout = 2000): Promise<Outcome> {
  return new Promise((resolve) => {
    const worker = new Worker(new URL('./worker.ts', import.meta.url), {
      type: 'module',
    })
    const finish = (outcome: Outcome) => {
      clearTimeout(timer)
      worker.terminate()
      resolve(outcome)
    }
    const timer = setTimeout(
      () =>
        finish({
          printed: [],
          error:
            'This took too long, so it was stopped. Is there a loop that never ends?',
        }),
      timeout,
    )
    worker.addEventListener('message', (event: MessageEvent<Outcome>) =>
      finish(event.data),
    )
    worker.addEventListener('error', (event) =>
      finish({ printed: [], error: event.message || 'Something went wrong.' }),
    )
    worker.postMessage(code)
  })
}
