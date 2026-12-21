/**
 * Takes the place of src/games/maze/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { neighbor } from './step01-neighbor.ts'
export { directionTo } from './step02-directionTo.ts'
export { isInside } from './step03-isInside.ts'
export { canStep } from './step04-canStep.ts'
export { isAtExit } from './step05-isAtExit.ts'
export { unvisitedNeighbors } from './step06-unvisitedNeighbors.ts'
export { removeWall } from './step07-removeWall.ts'
export { carveMaze } from './step08-carveMaze.ts'
export { shortestWay } from './step09-shortestWay.ts'

// Start afresh when a step file is saved: a maze made by old code would
// linger.
import.meta.hot?.accept(() => location.reload())
