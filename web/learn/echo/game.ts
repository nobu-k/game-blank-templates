/**
 * Takes the place of src/games/echo/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { padForKey } from './step01-padForKey.ts'
export { isRoundComplete } from './step02-isRoundComplete.ts'
export { extendSequence } from './step03-extendSequence.ts'
export { isCorrectSoFar } from './step04-isCorrectSoFar.ts'
export { litPadAt } from './step05-litPadAt.ts'
export { speedFor } from './step06-speedFor.ts'
export { bestAfter } from './step07-bestAfter.ts'

// Start afresh when a step file is saved: a sequence made by old code would
// linger.
import.meta.hot?.accept(() => location.reload())
