/** The shapes of the game's data, and the numbers that define the game. */

/** What a square holds: nothing yet, a filled square, or a cross: "empty". */
export type Mark = 'empty' | 'filled' | 'crossed'

/** The squares of one row from left to right, or of one column from the top. */
export type Line = readonly Mark[]

/**
 * Rows from top to bottom, each a list of marks from left to right, so the
 * mark at a cell is `grid[row][col]`. Grids are square.
 */
export type Grid = readonly Line[]

/** A square on the grid. Column 0 is on the left, row 0 at the top. */
export interface Cell {
  readonly col: number
  readonly row: number
}

/**
 * The lengths of the runs of filled squares in a line, in order, as the
 * numbers beside a row or above a column show them. A line with no filled
 * squares has none, and shows a 0.
 */
export type Clue = readonly number[]

export interface Clues {
  /** One clue for each row, from the top. */
  readonly rows: readonly Clue[]
  /** One clue for each column, from the left. */
  readonly columns: readonly Clue[]
}

export const SIZES = [5, 10] as const
export type Size = (typeof SIZES)[number]

/** How likely each square of a Random puzzle is to be filled. */
export const FILL_CHANCE = 0.6

/** A hand-made picture, or one made of random squares. */
export const KINDS = ['picture', 'random'] as const
export type Kind = (typeof KINDS)[number]

/** The color a solved picture shows in. */
export const PICTURE_COLORS = [
  'red',
  'yellow',
  'blue',
  'green',
  'purple',
] as const
export type PictureColor = (typeof PICTURE_COLORS)[number]

export interface Picture {
  /** What it shows, as in "It’s a heart". */
  readonly name: string
  readonly color: PictureColor
  /** Filled and empty squares only. */
  readonly grid: Grid
}

/** What a click or tap does: fill squares, or cross them out. */
export type Tool = 'fill' | 'cross'

/** A click or drag that is still going on. */
export interface Stroke {
  /** Where it began, and the square it has reached. */
  readonly from: Cell
  readonly to: Cell
  /**
   * The mark the first square had, and the one it got. The stroke gives the
   * new mark to the squares on its line that had the same one as the first.
   */
  readonly was: Mark
  readonly mark: Mark
  /** The grid before the stroke began. */
  readonly before: Grid
}

/** The fastest solve for each size, in seconds. */
export type BestTimes = Readonly<Partial<Record<Size, number>>>

export interface GameState {
  readonly size: Size
  readonly kind: Kind
  /** Which picture of PICTURES[size] this is, or null for a random one. */
  readonly number: number | null
  /** What the picture shows, or null for a random one. */
  readonly name: string | null
  readonly color: PictureColor
  readonly clues: Clues
  /** The player's marks. */
  readonly grid: Grid
  /** The grid before each earlier stroke, oldest first, for Undo. */
  readonly past: readonly Grid[]
  readonly stroke: Stroke | null
  /** When the first mark was made and when the puzzle was solved, in ms. */
  readonly startedAt: number | null
  readonly endedAt: number | null
  readonly best: BestTimes
  /** Whether solving this puzzle set a new best time. */
  readonly isRecord: boolean
}
