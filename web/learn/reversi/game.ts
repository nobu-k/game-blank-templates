/**
 * Takes the place of src/games/reversi/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { pieceAt } from './step01-pieceAt.ts'
export { nextCell } from './step02-nextCell.ts'
export { placeDiscs } from './step03-placeDiscs.ts'
export { flipsInDirection } from './step04-flipsInDirection.ts'
export { flipsFor } from './step05-flipsFor.ts'
export { legalMoves } from './step06-legalMoves.ts'
export { countDiscs } from './step07-countDiscs.ts'
export { nextPlayer } from './step08-nextPlayer.ts'
export { mostFlips } from './step09-mostFlips.ts'
export { squareValue } from './step10-squareValue.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
