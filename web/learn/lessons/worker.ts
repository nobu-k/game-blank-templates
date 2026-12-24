// Runs the playground's code for runInWorker.ts.
import { run } from './run.ts'

addEventListener('message', (event: MessageEvent<string>) => {
  postMessage(run(event.data))
})
