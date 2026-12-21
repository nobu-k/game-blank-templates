import type { Move, Pegs } from './types.ts'

// For the tests and for the checks in learn/towers/steps.ts. They describe
// what a learner's function returns, so they must not trust it.

/** Pegs as they are written in code, such as [[3, 2], [1], []]. */
export function describePegs(pegs: Pegs): string {
  if (!Array.isArray(pegs)) return JSON.stringify(pegs) ?? String(pegs)
  const each = pegs.map((peg) =>
    Array.isArray(peg) ? `[${peg.join(', ')}]` : String(peg),
  )
  return `[${each.join(', ')}]`
}

/**
 * A picture of the pegs from the side, as the page shows them: each disc is
 * its number, and | is the bare peg.
 *
 *      1   |   |
 *      2   |   |
 *      3   |   |
 *     --- --- ---
 */
export function drawPegs(pegs: Pegs): string {
  const height = Math.max(1, ...pegs.map((peg) => peg.length))
  const rows: string[] = []
  for (let level = height - 1; level >= 0; level--) {
    const row = pegs.map((peg) => String(peg[level] ?? '|').padStart(2) + ' ')
    rows.push(row.join(' ').trimEnd())
  }
  rows.push(pegs.map(() => '---').join(' '))
  return rows.join('\n')
}

export function describeMove(move: Move): string {
  if (typeof move !== 'object' || move === null) return String(move)
  return `{ from: ${move.from}, to: ${move.to} }`
}

/** One move per line, in order. */
export function describeMoves(moves: readonly Move[]): string {
  if (!Array.isArray(moves)) return String(moves)
  if (moves.length === 0) return 'an empty list'
  const count = `(${moves.length} ${moves.length === 1 ? 'move' : 'moves'})`
  return [...moves.map(describeMove), count].join('\n')
}
