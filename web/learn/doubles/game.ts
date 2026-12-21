/**
 * Takes the place of src/games/doubles/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { emptyCells } from './step01-emptyCells.ts'
export { addRandomTile } from './step02-addRandomTile.ts'
export { slideRow } from './step03-slideRow.ts'
export { mergeRow } from './step04-mergeRow.ts'
export { moveLeft } from './step05-moveLeft.ts'
export { rotate } from './step06-rotate.ts'
export { move } from './step07-move.ts'
export { canMove } from './step08-canMove.ts'
export { highestTile } from './step09-highestTile.ts'
export { undo } from './step10-undo.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
