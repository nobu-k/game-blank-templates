/** Where the pits, stores and stones are drawn, in board units. */

export const WIDTH = 800
export const HEIGHT = 284

/** Each pit and store has a column 100 wide: purple's store, six pits, green's store. */
const COLUMN = 100
export const PIT_RADIUS = 40
const TOP_ROW = 82
const BOTTOM_ROW = 202

/** The two rows of pits each lie in a tray, and the stores are as tall as both. */
export const TRAY_TOP = 34
export const TRAY_BOTTOM = 250
export const MIDDLE = (TRAY_TOP + TRAY_BOTTOM) / 2
export const TRAY_HEIGHT = 96
export const STORE_WIDTH = 84

/** Where the numbers go: above the top row and below the bottom one. */
export const TOP_LABELS = 17
export const BOTTOM_LABELS = 268

export interface Point {
  readonly x: number
  readonly y: number
}

export function isStore(index: number): boolean {
  return index === 6 || index === 13
}

/** Whether `index` is on the top row, or is purple's store on the left. */
export function isTop(index: number): boolean {
  return index > 6
}

/** The column of a pit or store from the left: 0 is purple's store, 7 green's. */
export function columnOf(index: number): number {
  if (index === 13) return 0
  if (index === 6) return 7
  return index < 6 ? index + 1 : 13 - index
}

/** The middle of a pit or store. */
export function centerOf(index: number): Point {
  const x = columnOf(index) * COLUMN + COLUMN / 2
  if (isStore(index)) return { x, y: MIDDLE }
  return { x, y: isTop(index) ? TOP_ROW : BOTTOM_ROW }
}

/** The pit under a point, or null if there is none. */
export function pitAt({ x, y }: Point): number | null {
  const column = Math.floor(x / COLUMN)
  if (column < 1 || column > 6 || y < TRAY_TOP - 20 || y > TRAY_BOTTOM + 20) {
    return null
  }
  return y < MIDDLE ? 13 - column : column - 1
}

/** Where the number of stones in a pit or store is written. */
export function labelOf(index: number): Point {
  return { x: centerOf(index).x, y: isTop(index) ? TOP_LABELS : BOTTOM_LABELS }
}

/** Where the hand hovers over a pit or store: at its edge, toward the middle. */
export function handOf(index: number): Point {
  const { x, y } = centerOf(index)
  if (isStore(index)) return { x, y }
  return { x, y: isTop(index) ? y + PIT_RADIUS : y - PIT_RADIUS }
}

export interface Stone extends Point {
  readonly r: number
  /** Which of the four shades it has. */
  readonly shade: number
}

const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5))

/**
 * Stones in a pit, spiraling out from the middle. Up to 10 have their full
 * size, and more get smaller so that they still fit.
 */
function pitStones(count: number, index: number): Stone[] {
  const scale = Math.sqrt(10 / Math.max(count, 10))
  const spread = 9.6 * scale
  const turn = index * 1.7
  return Array.from({ length: count }, (_, stone) => {
    const angle = stone * GOLDEN_ANGLE + turn
    const distance = spread * Math.sqrt(stone + 0.5)
    return {
      x: Math.cos(angle) * distance,
      y: Math.sin(angle) * distance,
      r: Math.max(9 * scale, 3.5),
      shade: (index * 5 + stone * 3) % 4,
    }
  })
}

/** Places in a store, closest to its middle first, in rows that interlock. */
const STORE_PLACES: Point[] = (() => {
  const places: Point[] = []
  for (let row = -6; row <= 6; row++) {
    const xs = row % 2 === 0 ? [-25.5, -8.5, 8.5, 25.5] : [-17, 0, 17]
    for (const x of xs) places.push({ x, y: row * 15 })
  }
  const distance = ({ x, y }: Point) => (x / 0.8) ** 2 + (y / 2.4) ** 2
  return places.sort((a, b) => distance(a) - distance(b))
})()

/** Stones in a store, heaped from the middle out. */
function storeStones(count: number, index: number): Stone[] {
  const scale = Math.sqrt(
    STORE_PLACES.length / Math.max(count, STORE_PLACES.length),
  )
  return Array.from({ length: count }, (_, stone) => {
    const place = STORE_PLACES[stone % STORE_PLACES.length]
    const wobble = ((stone * 7 + index) % 5) - 2
    return {
      x: place.x * scale + wobble * 0.6,
      y: place.y * scale - wobble * 0.5,
      r: 8.2 * scale,
      shade: (index + stone * 3) % 4,
    }
  })
}

/** Where to draw the stones of a pit or store, around its middle. */
export function stonesOf(count: number, index: number): Stone[] {
  return isStore(index) ? storeStones(count, index) : pitStones(count, index)
}
