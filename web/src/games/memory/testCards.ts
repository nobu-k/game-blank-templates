import type { Card, Cards, Status } from './types.ts'

/**
 * Builds cards from a list such as `'0 up, 1 down, 0 found'`: a picture and a
 * status for each card, in order.
 */
export function cardsFrom(list: string): Card[] {
  return list.split(',').map((each) => {
    const [picture, status] = each.trim().split(/\s+/)
    return { picture: Number(picture), status: status as Status }
  })
}

/** Draws cards as a table with a column for each card, the way the checks show them. */
export function describeCards(cards: Cards): string {
  if (cards.length === 0) return 'no cards'
  const rows: [string, string[]][] = [
    ['index', cards.map((_, index) => String(index))],
    ['picture', cards.map((card) => String(card?.picture))],
    ['status', cards.map((card) => String(card?.status))],
  ]
  // At least as wide as 'found', so tables of the same cards line up.
  const width = Math.max(
    5,
    ...rows.flatMap(([, cells]) => cells.map((cell) => cell.length)),
  )
  return rows
    .map(([label, cells]) =>
      [label.padEnd(8), ...cells.map((cell) => cell.padEnd(width + 1))]
        .join('')
        .trimEnd(),
    )
    .join('\n')
}
