/**
 * Takes the place of src/games/minesweeper/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { reveal } from './step01-reveal.ts'
export { neighborsOf } from './step02-neighborsOf.ts'
export { placeMines } from './step03-placeMines.ts'
export { countMinesAround } from './step04-countMinesAround.ts'
export { revealArea } from './step05-revealArea.ts'
export { toggleFlag } from './step06-toggleFlag.ts'
export { minesLeft } from './step07-minesLeft.ts'
export { isWon } from './step08-isWon.ts'
export { revealMines } from './step09-revealMines.ts'
export { chord } from './step10-chord.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
