/**
 * Takes the place of src/games/fourinarow/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { lowestEmptyRow } from './step01-lowestEmptyRow.ts'
export { dropDisc } from './step02-dropDisc.ts'
export { nextDisc } from './step03-nextDisc.ts'
export { validColumns } from './step04-validColumns.ts'
export { lineOfFour } from './step05-lineOfFour.ts'
export { winner } from './step06-winner.ts'
export { isFull } from './step07-isFull.ts'
export { winningColumn } from './step08-winningColumn.ts'
export { minimax } from './step09-minimax.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
