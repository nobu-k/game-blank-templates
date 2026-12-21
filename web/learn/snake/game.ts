/**
 * Takes the place of src/games/snake/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { nextCell } from './step01-nextCell.ts'
export { moveSnake } from './step02-moveSnake.ts'
export { turn } from './step03-turn.ts'
export { hitsWall } from './step04-hitsWall.ts'
export { sameCell } from './step05-sameCell.ts'
export { randomFreeCell } from './step06-randomFreeCell.ts'
export { moveOrGrow } from './step07-moveOrGrow.ts'
export { hitsItself } from './step08-hitsItself.ts'
export { speedFor } from './step09-speedFor.ts'

// Start afresh when a step file is saved: a snake made by old code would
// linger.
import.meta.hot?.accept(() => location.reload())
