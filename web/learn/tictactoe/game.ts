/**
 * Takes the place of src/games/tictactoe/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { placeMark } from './step01-placeMark.ts'
export { nextMark } from './step02-nextMark.ts'
export { emptySquares } from './step03-emptySquares.ts'
export { threeInARow } from './step04-threeInARow.ts'
export { winner } from './step05-winner.ts'
export { isFull } from './step06-isFull.ts'
export { winningMove } from './step07-winningMove.ts'
export { minimax } from './step08-minimax.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
