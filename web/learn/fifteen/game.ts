/**
 * Takes the place of src/games/fifteen/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { cellOf } from './step01-cellOf.ts'
export { findGap } from './step02-findGap.ts'
export { slide } from './step03-slide.ts'
export { canSlide } from './step04-canSlide.ts'
export { formatTime } from './step05-formatTime.ts'
export { isSolved } from './step06-isSolved.ts'
export { shuffle } from './step07-shuffle.ts'
export { tileForArrow } from './step08-tileForArrow.ts'
export { slideLine } from './step09-slideLine.ts'

// Start afresh when a step file is saved: puzzles made by old code would linger.
import.meta.hot?.accept(() => location.reload())
