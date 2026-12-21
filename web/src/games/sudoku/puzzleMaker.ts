/**
 * Makes the puzzles in puzzles.ts, and checks them in puzzles.test.ts. The
 * game itself doesn't use this file.
 *
 * Every puzzle has exactly one solution, and its level says which ways of
 * reasoning it needs (see `rate`). To print a new set:
 *
 *     node -e "import('./src/games/sudoku/puzzleMaker.ts').then((m) => console.log(m.printPuzzles(8)))"
 *
 * It works with bit masks rather than the functions in game.ts, so it can try
 * thousands of grids quickly: bit d - 1 of a mask stands for the digit d.
 */
import type { Level } from './types.ts'

const ALL = 0x1ff

const UNITS: number[][] = []
for (let i = 0; i < 9; i++) {
  UNITS.push(Array.from({ length: 9 }, (_, k) => i * 9 + k))
  UNITS.push(Array.from({ length: 9 }, (_, k) => k * 9 + i))
  const top = Math.floor(i / 3) * 27 + (i % 3) * 3
  UNITS.push(Array.from({ length: 9 }, (_, k) => top + Math.floor(k / 3) * 9 + (k % 3)))
}
const UNITS_OF = Array.from({ length: 81 }, (_, cell) =>
  UNITS.filter((unit) => unit.includes(cell)),
)
const PEERS = Array.from({ length: 81 }, (_, cell) => [
  ...new Set(UNITS_OF[cell].flat().filter((other) => other !== cell)),
])

const bitCount = (mask: number) => {
  let count = 0
  for (let m = mask; m; m &= m - 1) count++
  return count
}
const digitOf = (mask: number) => 31 - Math.clz32(mask) + 1

function maskAt(grid: readonly number[], cell: number): number {
  let used = 0
  for (const peer of PEERS[cell]) if (grid[peer]) used |= 1 << (grid[peer] - 1)
  return ALL & ~used
}

/** How many solutions the grid has, counting no further than `limit`. */
export function countSolutions(start: readonly number[], limit = 2): number {
  const grid = [...start]
  let found = 0
  function search(): void {
    let best = -1
    let bestMask = 0
    let fewest = 10
    for (let cell = 0; cell < 81; cell++) {
      if (grid[cell]) continue
      const mask = maskAt(grid, cell)
      const count = bitCount(mask)
      if (count < fewest) {
        fewest = count
        best = cell
        bestMask = mask
        if (count <= 1) break
      }
    }
    if (best === -1) {
      found++
      return
    }
    for (let digit = 1; digit <= 9 && found < limit; digit++) {
      if (!(bestMask & (1 << (digit - 1)))) continue
      grid[best] = digit
      search()
      grid[best] = 0
    }
  }
  if (start.every((digit, cell) => !digit || maskAt(start, cell) & (1 << (digit - 1)))) {
    search()
  }
  return found
}

/**
 * How hard the grid is for a person, as the ways of reasoning it needs:
 * 1 if filling cells where only one digit fits is enough, 2 if it also
 * needs digits that fit in only one cell of a row, column or box, 3 if it
 * needs pencil-mark tricks too (pairs, and digits locked into one line of a
 * box), and 4 if even those aren't enough.
 */
export function rate(start: readonly number[]): 1 | 2 | 3 | 4 {
  const grid = [...start]
  const masks = grid.map((digit, cell) => (digit ? 0 : maskAt(grid, cell)))
  let level: 1 | 2 | 3 = 1

  function place(cell: number, digit: number) {
    grid[cell] = digit
    masks[cell] = 0
    for (const peer of PEERS[cell]) masks[peer] &= ~(1 << (digit - 1))
  }

  function nakedSingle(): boolean {
    for (let cell = 0; cell < 81; cell++) {
      if (!grid[cell] && bitCount(masks[cell]) === 1) {
        place(cell, digitOf(masks[cell]))
        return true
      }
    }
    return false
  }

  function hiddenSingle(): boolean {
    for (const unit of UNITS) {
      for (let digit = 1; digit <= 9; digit++) {
        const bit = 1 << (digit - 1)
        const spots = unit.filter((cell) => masks[cell] & bit)
        if (spots.length === 1 && !unit.some((cell) => grid[cell] === digit)) {
          place(spots[0], digit)
          return true
        }
      }
    }
    return false
  }

  /** Removes candidates with pairs and locked digits. True if any went. */
  function eliminate(): boolean {
    let changed = false
    const remove = (cells: number[], mask: number) => {
      for (const cell of cells) {
        if (masks[cell] & mask) {
          masks[cell] &= ~mask
          changed = true
        }
      }
    }
    for (const unit of UNITS) {
      const open = unit.filter((cell) => !grid[cell])
      // Naked pairs: two cells with the same two candidates.
      for (const a of open) {
        if (bitCount(masks[a]) !== 2) continue
        const b = open.find((other) => other !== a && masks[other] === masks[a])
        if (b !== undefined) {
          remove(open.filter((cell) => cell !== a && cell !== b), masks[a])
        }
      }
      // Hidden pairs: two digits that fit only in the same two cells.
      for (let d1 = 0; d1 < 9; d1++) {
        for (let d2 = d1 + 1; d2 < 9; d2++) {
          const s1 = open.filter((cell) => masks[cell] & (1 << d1))
          const s2 = open.filter((cell) => masks[cell] & (1 << d2))
          if (s1.length === 2 && s2.length === 2 && s1[0] === s2[0] && s1[1] === s2[1]) {
            const keep = (1 << d1) | (1 << d2)
            for (const cell of s1) {
              if (masks[cell] & ~keep) {
                masks[cell] &= keep
                changed = true
              }
            }
          }
        }
      }
      // Locked digits: all spots for a digit in this unit also lie in another
      // unit, so the digit can't go anywhere else in that one.
      for (let digit = 0; digit < 9; digit++) {
        const spots = open.filter((cell) => masks[cell] & (1 << digit))
        if (spots.length < 2) continue
        for (const other of UNITS_OF[spots[0]]) {
          if (other === unit || !spots.every((cell) => other.includes(cell))) continue
          remove(other.filter((cell) => !grid[cell] && !spots.includes(cell)), 1 << digit)
        }
      }
    }
    return changed
  }

  for (;;) {
    if (!grid.includes(0)) return level
    if (nakedSingle()) continue
    if (hiddenSingle()) {
      level = Math.max(level, 2) as 2 | 3
      continue
    }
    if (eliminate()) {
      level = 3
      continue
    }
    return 4
  }
}

/**
 * How many grids a plain search tries before it finds the solution: fill the
 * first empty cell with each digit that fits, from 1 up, and go on. That's
 * what learners write in the last step, so it has to stay small.
 */
export function searchSize(start: readonly number[]): number {
  const grid = [...start]
  let tries = 0
  function search(): boolean {
    tries++
    const cell = grid.indexOf(0)
    if (cell === -1) return true
    const mask = maskAt(grid, cell)
    for (let digit = 1; digit <= 9; digit++) {
      if (!(mask & (1 << (digit - 1)))) continue
      grid[cell] = digit
      if (search()) return true
    }
    grid[cell] = 0
    return false
  }
  search()
  return tries
}

/** A random full grid. */
function randomSolution(random: () => number): number[] {
  const grid = Array(81).fill(0)
  function fill(cell: number): boolean {
    if (cell === 81) return true
    const digits = [1, 2, 3, 4, 5, 6, 7, 8, 9]
    for (let i = digits.length - 1; i > 0; i--) {
      const j = Math.floor(random() * (i + 1))
      ;[digits[i], digits[j]] = [digits[j], digits[i]]
    }
    const mask = maskAt(grid, cell)
    for (const digit of digits) {
      if (!(mask & (1 << (digit - 1)))) continue
      grid[cell] = digit
      if (fill(cell + 1)) return true
    }
    grid[cell] = 0
    return false
  }
  fill(0)
  return grid
}

/** What each level asks of a puzzle. */
export const TARGETS: Record<Level, { rating: number; givens: [number, number]; search: number }> = {
  easy: { rating: 1, givens: [36, 40], search: 400 },
  medium: { rating: 2, givens: [28, 32], search: 1500 },
  hard: { rating: 3, givens: [24, 28], search: 1500 },
}

export interface MadePuzzle {
  givens: string
  solution: string
}

/**
 * Takes givens away from a random full grid, in pairs on opposite sides of
 * the middle, as long as the solution stays the only one and the puzzle
 * doesn't get harder than the level. Null if this grid doesn't make it.
 */
export function makePuzzle(level: Level, random: () => number = Math.random): MadePuzzle | null {
  const target = TARGETS[level]
  const solution = randomSolution(random)
  const grid = [...solution]
  const order = Array.from({ length: 41 }, (_, cell) => cell)
  for (let i = order.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1))
    ;[order[i], order[j]] = [order[j], order[i]]
  }
  let givens = 81
  for (const cell of order) {
    const pair = cell === 40 ? [40] : [cell, 80 - cell]
    if (givens - pair.length < target.givens[0]) continue
    const kept = pair.map((each) => grid[each])
    for (const each of pair) grid[each] = 0
    if (countSolutions(grid) === 1 && rate(grid) <= target.rating) {
      givens -= pair.length
    } else {
      pair.forEach((each, k) => (grid[each] = kept[k]))
    }
  }
  if (givens > target.givens[1] || rate(grid) !== target.rating) return null
  if (searchSize(grid) > target.search) return null
  return { givens: grid.join('').replaceAll('0', '.'), solution: solution.join('') }
}

/** The text of a new puzzles.ts, with `count` puzzles for each level. */
export function printPuzzles(count: number, random: () => number = Math.random): string {
  const lines = [
    "import type { Level } from './types.ts'",
    '',
    '/**',
    ' * The puzzles, each as its givens and its solution: 81 characters row by row',
    ' * from the top left, with a dot for an empty cell. Every puzzle has exactly',
    ' * one solution. They were made with puzzleMaker.ts, which also says what each',
    ' * level asks of the player, and puzzles.test.ts checks them.',
    ' */',
    'export const PUZZLES: Readonly<Record<Level, readonly (readonly [string, string])[]>> = {',
  ]
  for (const level of Object.keys(TARGETS) as Level[]) {
    lines.push(`  ${level}: [`)
    for (let made = 0; made < count; ) {
      const puzzle = makePuzzle(level, random)
      if (!puzzle) continue
      made++
      lines.push(`    ['${puzzle.givens}', '${puzzle.solution}'],`)
    }
    lines.push('  ],')
  }
  lines.push('}')
  return lines.join('\n')
}
