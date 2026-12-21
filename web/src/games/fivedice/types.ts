/** The shapes of the game's data, and the numbers that define the game. */

/** The faces of the five dice from left to right, each a number from 1 to 6. */
export type Dice = readonly number[]

/** For each die, from left to right, whether you keep it when you roll again. */
export type Kept = readonly boolean[]

/** The top half of the sheet: one row for each face. */
export const UPPER = [
  'ones',
  'twos',
  'threes',
  'fours',
  'fives',
  'sixes',
] as const

/** The bottom half of the sheet: the combinations. */
export const LOWER = [
  'threeKind',
  'fourKind',
  'fullHouse',
  'smallStraight',
  'largeStraight',
  'fiveKind',
  'chance',
] as const

/** Every row of the score sheet, top to bottom. */
export const CATEGORIES = [...UPPER, ...LOWER] as const

export type Category = (typeof CATEGORIES)[number]

/** What the sheet calls each row. */
export const CATEGORY_NAMES: Readonly<Record<Category, string>> = {
  ones: 'Ones',
  twos: 'Twos',
  threes: 'Threes',
  fours: 'Fours',
  fives: 'Fives',
  sixes: 'Sixes',
  threeKind: 'Three of a kind',
  fourKind: 'Four of a kind',
  fullHouse: 'Full house',
  smallStraight: 'Small straight',
  largeStraight: 'Large straight',
  fiveKind: 'Five of a kind',
  chance: 'Chance',
}

/**
 * The scores written on the sheet so far. A category that hasn't been scored
 * yet isn't in it: `sheet.fullHouse` is undefined until then.
 */
export type Sheet = Readonly<Partial<Record<Category, number>>>

export const DICE_COUNT = 5
export const ROLLS_PER_TURN = 3
/** One turn for every row of the sheet. */
export const TURNS = CATEGORIES.length
/** Ones to Sixes earn a bonus when they add up to this or more. */
export const BONUS_AT = 63

export interface GameState {
  readonly dice: Dice
  readonly kept: Kept
  /** How often the dice were rolled this turn: 0 before the first roll. */
  readonly rolls: number
  readonly sheet: Sheet
  /** The category scored last, or null before the first one. */
  readonly last: Category | null
  /** The highest total of any game, which the page saves. */
  readonly best: number
  /** `best` when this game started, to tell whether it set a new one. */
  readonly bestBefore: number
  /** Goes up with every roll, so the page can tell which dice to animate. */
  readonly rollCount: number
  /** For each die, the `rollCount` of the roll that last threw it. */
  readonly rolledAt: readonly number[]
}

/** How long the dice tumble before they land, in milliseconds. */
export const TUMBLE_TIME = 520
