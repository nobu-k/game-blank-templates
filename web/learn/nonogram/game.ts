/**
 * Takes the place of src/games/nonogram/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { cellAt } from './step01-cellAt.ts'
export { nextMark } from './step02-nextMark.ts'
export { rowOf } from './step03-rowOf.ts'
export { columnOf } from './step04-columnOf.ts'
export { runsOf } from './step05-runsOf.ts'
export { lineDone } from './step06-lineDone.ts'
export { isSolved } from './step07-isSolved.ts'
export { paintLine } from './step08-paintLine.ts'
export { randomPicture } from './step09-randomPicture.ts'

// Start afresh when a step file is saved: clues made by old code would linger.
import.meta.hot?.accept(() => location.reload())
