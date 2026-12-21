/**
 * Takes the place of src/games/lightsout/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { isLit } from './step01-isLit.ts'
export { flip } from './step02-flip.ts'
export { neighborsOf } from './step03-neighborsOf.ts'
export { press } from './step04-press.ts'
export { countLit } from './step05-countLit.ts'
export { isSolved } from './step06-isSolved.ts'
export { randomPuzzle } from './step07-randomPuzzle.ts'
export { chaseHint } from './step08-chaseHint.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
