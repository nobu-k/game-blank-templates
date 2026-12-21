/**
 * Takes the place of src/games/codebreaker/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { addPeg } from './step01-addPeg.ts'
export { removePeg } from './step02-removePeg.ts'
export { isComplete } from './step03-isComplete.ts'
export { randomCode } from './step04-randomCode.ts'
export { exactMatches } from './step05-exactMatches.ts'
export { colorCounts } from './step06-colorCounts.ts'
export { answer } from './step07-answer.ts'
export { isSolved } from './step08-isSolved.ts'
export { allCodes } from './step09-allCodes.ts'
export { stillPossible } from './step10-stillPossible.ts'

// Start afresh when a step file is saved: a code made by old code would linger.
import.meta.hot?.accept(() => location.reload())
