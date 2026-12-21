/**
 * Takes the place of src/games/samegame/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { randomColor } from './step01-randomColor.ts'
export { tileAt } from './step02-tileAt.ts'
export { removeFromColumn } from './step03-removeFromColumn.ts'
export { neighborsOf } from './step04-neighborsOf.ts'
export { matchingNeighbors } from './step05-matchingNeighbors.ts'
export { groupAt } from './step06-groupAt.ts'
export { isRemovable } from './step07-isRemovable.ts'
export { closeGaps } from './step08-closeGaps.ts'
export { countTiles } from './step09-countTiles.ts'
export { groupScore } from './step10-groupScore.ts'
export { hasMoves } from './step11-hasMoves.ts'
export { clampCell } from './step12-clampCell.ts'
export { undo } from './step13-undo.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
