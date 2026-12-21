/**
 * Takes the place of src/games/memory/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { canFlip } from './step01-canFlip.ts'
export { makePairs } from './step02-makePairs.ts'
export { isMatch } from './step03-isMatch.ts'
export { endTurn } from './step04-endTurn.ts'
export { shuffle } from './step05-shuffle.ts'
export { pairsFound } from './step06-pairsFound.ts'
export { turnsTaken } from './step07-turnsTaken.ts'
export { isWon } from './step08-isWon.ts'
export { bestAfter } from './step09-bestAfter.ts'
export { moveCursor } from './step10-moveCursor.ts'

// Start afresh when a step file is saved: cards dealt by old code would linger.
import.meta.hot?.accept(() => location.reload())
