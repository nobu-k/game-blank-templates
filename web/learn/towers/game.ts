/**
 * Takes the place of src/games/towers/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { startPegs } from './step01-startPegs.ts'
export { topDisc } from './step02-topDisc.ts'
export { move } from './step03-move.ts'
export { canMove } from './step04-canMove.ts'
export { isSolved } from './step05-isSolved.ts'
export { fewestMoves } from './step06-fewestMoves.ts'
export { spareOf } from './step07-spareOf.ts'
export { solve } from './step08-solve.ts'
export { rating } from './step09-rating.ts'

// Start afresh when a step file is saved: pegs made by old code would linger.
import.meta.hot?.accept(() => location.reload())
