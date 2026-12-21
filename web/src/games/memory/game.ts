/**
 * The logic of Memory as small pure functions, in the order in which the
 * exercises in learn/ build them up. Each is the solution to one exercise.
 */
import type { Card, Cards, Move } from './types.ts'

/** Whether the card at `index` may be turned over now. */
export function canFlip(cards: Cards, index: number): boolean {
  const faceUp = cards.filter((card) => card.status === 'up')
  return cards[index].status === 'down' && faceUp.length < 2
}

/** Every picture from 0 up to `pairCount` twice: [0, 0, 1, 1, …]. */
export function makePairs(pairCount: number): number[] {
  const pictures: number[] = []
  for (let picture = 0; picture < pairCount; picture++) {
    pictures.push(picture, picture)
  }
  return pictures
}

/** Whether two cards are a pair: they have the same picture. */
export function isMatch(first: Card, second: Card): boolean {
  return first.picture === second.picture
}

/**
 * The cards after a turn: the two face-up cards are found if they are a pair,
 * and face down again if not.
 */
export function endTurn(cards: Cards): Cards {
  const faceUp = cards.filter((card) => card.status === 'up')
  const status = isMatch(faceUp[0], faceUp[1]) ? 'found' : 'down'
  return cards.map((card) =>
    card.status === 'up' ? { ...card, status } : card,
  )
}

/** A new list with the same numbers in a random order: the Fisher-Yates shuffle. */
export function shuffle(
  list: readonly number[],
  random: () => number = Math.random,
): number[] {
  const result = [...list]
  for (let i = result.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1))
    ;[result[i], result[j]] = [result[j], result[i]]
  }
  return result
}

/** How many pairs have been found. Cards that are up don't count yet. */
export function pairsFound(cards: Cards): number {
  return cards.filter((card) => card.status === 'found').length / 2
}

/** The turns taken after turning over `flips` cards. Two make a turn. */
export function turnsTaken(flips: number): number {
  return Math.floor(flips / 2)
}

/** Whether every card has been found. */
export function isWon(cards: Cards): boolean {
  return cards.every((card) => card.status === 'found')
}

/**
 * The best score after a game won in `turns`: the fewest turns so far.
 * `best` is null before the first win.
 */
export function bestAfter(best: number | null, turns: number): number | null {
  return best === null || turns < best ? turns : best
}

/**
 * The card one `move` away from `index`, on a table `size` cards wide. At
 * the edge, `index` itself.
 */
export function moveCursor(index: number, move: Move, size: number): number {
  const col = (index % size) + move.col
  const row = Math.floor(index / size) + move.row
  if (col < 0 || col >= size || row < 0 || row >= size) return index
  return row * size + col
}
