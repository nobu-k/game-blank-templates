/**
 * Takes the place of src/games/bricks/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { paddleX } from './step01-paddleX.ts'
export { moveBall } from './step02-moveBall.ts'
export { bounceOffWalls } from './step03-bounceOffWalls.ts'
export { ballLost } from './step04-ballLost.ts'
export { overlaps } from './step05-overlaps.ts'
export { bounceOffPaddle } from './step06-bounceOffPaddle.ts'
export { hitBrick } from './step07-hitBrick.ts'
export { bounceOffBrick } from './step08-bounceOffBrick.ts'
export { brickPoints } from './step09-brickPoints.ts'
export { buildWall } from './step10-buildWall.ts'
export { speedFor } from './step11-speedFor.ts'

// Start afresh when a step file is saved: a ball moved by old code would
// linger.
import.meta.hot?.accept(() => location.reload())
