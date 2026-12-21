/**
 * Takes the place of src/games/seabattle/game.ts in learning mode (see
 * learn/vite.config.ts), so the game runs on the functions you write in the
 * step files.
 */
export { shipCells } from './step01-shipCells.ts'
export { fitsOnGrid } from './step02-fitsOnGrid.ts'
export { touchesFleet } from './step03-touchesFleet.ts'
export { randomFleet } from './step04-randomFleet.ts'
export { hasCell } from './step05-hasCell.ts'
export { shipAt } from './step06-shipAt.ts'
export { isSunk } from './step07-isSunk.ts'
export { shipsLeft } from './step08-shipsLeft.ts'
export { fleetSunk } from './step09-fleetSunk.ts'
export { computerShot } from './step10-computerShot.ts'
export { cellsAround } from './step11-cellsAround.ts'

// Start afresh when a step file is saved: fleets made by old code would linger.
import.meta.hot?.accept(() => location.reload())
