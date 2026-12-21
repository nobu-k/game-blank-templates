/**
 * Takes the place of src/games/pegsolitaire/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { isOnBoard } from './step01-isOnBoard.ts'
export { pegAt } from './step02-pegAt.ts'
export { middleOf } from './step03-middleOf.ts'
export { canJump } from './step04-canJump.ts'
export { jump } from './step05-jump.ts'
export { jumpsFrom } from './step06-jumpsFrom.ts'
export { pegsLeft } from './step07-pegsLeft.ts'
export { anyJumpLeft } from './step08-anyJumpLeft.ts'
export { ratingFor } from './step09-ratingFor.ts'
export { undo } from './step10-undo.ts'

// Start afresh when a step file is saved: boards made by old code would linger.
import.meta.hot?.accept(() => location.reload())
