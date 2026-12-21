/**
 * Takes the place of src/games/fivedice/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { rollDice } from './step01-rollDice.ts'
export { countFaces } from './step02-countFaces.ts'
export { sumOfDice } from './step03-sumOfDice.ts'
export { upperScore } from './step04-upperScore.ts'
export { hasOfAKind } from './step05-hasOfAKind.ts'
export { isFullHouse } from './step06-isFullHouse.ts'
export { longestRun } from './step07-longestRun.ts'
export { scoreFor } from './step08-scoreFor.ts'
export { upperBonus } from './step09-upperBonus.ts'
export { totalScore } from './step10-totalScore.ts'

// Start afresh when a step file is saved: scores written by old code would linger.
import.meta.hot?.accept(() => location.reload())
