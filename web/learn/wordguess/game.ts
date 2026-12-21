/**
 * Takes the place of src/games/wordguess/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { maskedWord } from './step01-maskedWord.ts'
export { letterForKey } from './step02-letterForKey.ts'
export { isMiss } from './step03-isMiss.ts'
export { missesLeft } from './step04-missesLeft.ts'
export { addGuess } from './step05-addGuess.ts'
export { letterState } from './step06-letterState.ts'
export { isWon } from './step07-isWon.ts'
export { pickWord } from './step08-pickWord.ts'
export { streakAfter } from './step09-streakAfter.ts'

// Start afresh when a step file is saved: a game played with old code would linger.
import.meta.hot?.accept(() => location.reload())
