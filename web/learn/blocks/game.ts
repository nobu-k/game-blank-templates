/**
 * Takes the place of src/games/blocks/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { movePiece } from './step01-movePiece.ts'
export { cellsOf } from './step02-cellsOf.ts'
export { fits } from './step03-fits.ts'
export { lockPiece } from './step04-lockPiece.ts'
export { dropDistance } from './step05-dropDistance.ts'
export { rotate } from './step06-rotate.ts'
export { wallKick } from './step07-wallKick.ts'
export { fullRows } from './step08-fullRows.ts'
export { clearRows } from './step09-clearRows.ts'
export { scoreFor } from './step10-scoreFor.ts'
export { speedFor } from './step11-speedFor.ts'
export { nextFromBag } from './step12-nextFromBag.ts'

// Start afresh when a step file is saved: a well made by old code would
// linger.
import.meta.hot?.accept(() => location.reload())
