/**
 * Takes the place of src/games/sudoku/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { rowOf } from './step01-rowOf.ts'
export { colOf } from './step02-colOf.ts'
export { boxOf } from './step03-boxOf.ts'
export { setValue } from './step04-setValue.ts'
export { toggleMark } from './step05-toggleMark.ts'
export { peers } from './step06-peers.ts'
export { conflicts } from './step07-conflicts.ts'
export { candidates } from './step08-candidates.ts'
export { singleCandidate } from './step09-singleCandidate.ts'
export { isSolved } from './step10-isSolved.ts'
export { solve } from './step11-solve.ts'

// Start afresh when a step file is saved: a game played with old code would linger.
import.meta.hot?.accept(() => location.reload())
