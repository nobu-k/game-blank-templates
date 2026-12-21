/** The shapes of the game's data, and the numbers that define the game. */

/** A square of the maze. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

export type Direction = 'up' | 'right' | 'down' | 'left'

/** The four directions, clockwise from up. Lists of neighbors keep this order. */
export const DIRECTIONS: readonly Direction[] = ['up', 'right', 'down', 'left']

/** The way back: `OPPOSITE.right` is 'left'. */
export const OPPOSITE: Readonly<Record<Direction, Direction>> = {
  up: 'down',
  right: 'left',
  down: 'up',
  left: 'right',
}

/**
 * The sides of one square, true where it has a wall. A wall between two
 * squares belongs to both: it's the `right` of the one on the left and the
 * `left` of the one on the right.
 */
export interface Walls {
  readonly up: boolean
  readonly right: boolean
  readonly down: boolean
  readonly left: boolean
}

/**
 * The squares row by row from the top, each row from left to right, so the
 * square in column `col` of row `row` is `maze[row][col]`. A maze has as
 * many rows as columns.
 */
export type Maze = readonly (readonly Walls[])[]

/** One true or false for each square, also as `visited[row][col]`. */
export type Visited = readonly (readonly boolean[])[]

/** Where every round starts: the top-left square. The exit is the bottom-right one. */
export const START: Cell = { col: 0, row: 0 }

export const SIZES = ['small', 'medium', 'large'] as const
export type Size = (typeof SIZES)[number]

/** How many squares wide, and high, a maze of each size is. */
export const SQUARES: Readonly<Record<Size, number>> = {
  small: 8,
  medium: 14,
  large: 20,
}

/** About how long the carving of a new maze takes to watch, in seconds. */
export const CARVE_SECONDS: Readonly<Record<Size, number>> = {
  small: 1,
  medium: 1.5,
  large: 2,
}

/** While an arrow key is held: seconds before the second step, and between the ones after it. */
export const HOLD_SECONDS = 0.22
export const REPEAT_SECONDS = 0.085

/** The fastest time for each size in seconds, or null before the first win. */
export type BestTimes = Readonly<Record<Size, number | null>>

/**
 * - carving: a new maze is being carved, and you watch
 * - ready: waiting for your first step, which starts the clock
 * - playing: walking, with the clock running
 * - won: at the exit
 */
export type Status = 'carving' | 'ready' | 'playing' | 'won'

/** What kept the last move from happening. */
export interface Bump {
  /** A wall, the edge of the maze, or a click on a square that isn't next to you. */
  readonly kind: 'wall' | 'edge' | 'far'
  readonly direction?: Direction
  /** Counts the bumps, so the page can shake the marker again for each one. */
  readonly count: number
}

/** A maze being carved, as the page shows it. */
export interface Carving {
  /** Every square the digger goes to in turn, going back included. */
  readonly walk: readonly Cell[]
  /** How far along the walk the digger is; a fraction between two squares. */
  readonly shown: number
  /** Squares per second. */
  readonly speed: number
  /** The maze so far, with the walls behind the digger knocked down. */
  readonly maze: Maze
  readonly carved: Visited
  /** The squares from the start to the digger, the way it can go back. */
  readonly stack: readonly Cell[]
}

export interface GameState {
  readonly size: Size
  readonly maze: Maze
  /** Where you are. */
  readonly player: Cell
  /** Every square you've been to this round. */
  readonly trail: Visited
  readonly steps: number
  /** Seconds since your first step. */
  readonly seconds: number
  readonly status: Status
  readonly carving: Carving | null
  /** Arrow keys held down, the last one pressed last. You walk its way. */
  readonly held: readonly Direction[]
  /** Counts up to the next step taken by holding a key, which comes at REPEAT_SECONDS. */
  readonly holdWait: number
  readonly showWay: boolean
  /** Whether Show way was on at some point this round. Then its time can't be a best. */
  readonly helped: boolean
  readonly best: BestTimes
  /** Whether this round ended with a new best time. */
  readonly isRecord: boolean
  readonly bump: Bump | null
  /** Counts the rounds, so the page knows when a new maze starts. */
  readonly round: number
}
