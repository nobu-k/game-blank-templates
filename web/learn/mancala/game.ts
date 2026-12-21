/**
 * Takes the place of src/games/mancala/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { pitsOf } from './step01-pitsOf.ts'
export { storeOf } from './step02-storeOf.ts'
export { nextPit } from './step03-nextPit.ts'
export { sow } from './step04-sow.ts'
export { isExtraTurn } from './step05-isExtraTurn.ts'
export { oppositePit } from './step06-oppositePit.ts'
export { capture } from './step07-capture.ts'
export { isOver } from './step08-isOver.ts'
export { sweep } from './step09-sweep.ts'
export { winner } from './step10-winner.ts'
export { chooseMove } from './step11-chooseMove.ts'

// Start afresh when a step file is saved: games made by old code would linger.
import.meta.hot?.accept(() => location.reload())
