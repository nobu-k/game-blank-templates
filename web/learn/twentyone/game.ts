/**
 * Takes the place of src/games/twentyone/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { newDeck } from './step01-newDeck.ts'
export { cardLabel } from './step02-cardLabel.ts'
export { shuffle } from './step03-shuffle.ts'
export { cardValue } from './step04-cardValue.ts'
export { handValue } from './step05-handValue.ts'
export { isBust } from './step06-isBust.ts'
export { isNatural } from './step07-isNatural.ts'
export { dealerShouldHit } from './step08-dealerShouldHit.ts'
export { outcome } from './step09-outcome.ts'
export { payout } from './step10-payout.ts'

// Start afresh when a step file is saved: cards dealt by old code would linger.
import.meta.hot?.accept(() => location.reload())
