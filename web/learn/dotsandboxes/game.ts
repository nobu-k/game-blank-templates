/**
 * Takes the place of src/games/dotsandboxes/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { nearestLine } from './step01-nearestLine.ts'
export { allLines } from './step02-allLines.ts'
export { isDrawn } from './step03-isDrawn.ts'
export { sidesDrawn } from './step04-sidesDrawn.ts'
export { boxesOf } from './step05-boxesOf.ts'
export { completedBy } from './step06-completedBy.ts'
export { drawLine } from './step07-drawLine.ts'
export { scores } from './step08-scores.ts'
export { isOver } from './step09-isOver.ts'
export { safeLines } from './step10-safeLines.ts'
export { chooseLine } from './step11-chooseLine.ts'

// Start afresh when a step file is saved: games made by old code would linger.
import.meta.hot?.accept(() => location.reload())
