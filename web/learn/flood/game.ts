/**
 * Takes the place of src/games/flood/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { colorAt } from './step01-colorAt.ts'
export { neighborsOf } from './step02-neighborsOf.ts'
export { recolor } from './step03-recolor.ts'
export { region } from './step04-region.ts'
export { isOneColor } from './step05-isOneColor.ts'
export { movesLeft } from './step06-movesLeft.ts'
export { regionSizeAfter } from './step07-regionSizeAfter.ts'
export { bestColor } from './step08-bestColor.ts'
export { randomBoard } from './step09-randomBoard.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
