/**
 * Takes the place of src/games/checkers/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { isDarkSquare } from './step01-isDarkSquare.ts'
export { startBoard } from './step02-startBoard.ts'
export { pieceAt } from './step03-pieceAt.ts'
export { forwardDirections } from './step04-forwardDirections.ts'
export { simpleMoves } from './step05-simpleMoves.ts'
export { jumpsFrom } from './step06-jumpsFrom.ts'
export { applyMove } from './step07-applyMove.ts'
export { legalMoves } from './step08-legalMoves.ts'
export { winner } from './step09-winner.ts'
export { countPieces } from './step10-countPieces.ts'
export { chooseMove } from './step11-chooseMove.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
