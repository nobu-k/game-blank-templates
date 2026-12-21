/** How the suits look: their names, symbols and drawings. */
import type { Card, Suit } from './types.ts'

export const SUIT_SYMBOLS: Record<Suit, string> = {
  spades: '♠',
  hearts: '♥',
  diamonds: '♦',
  clubs: '♣',
}

/** A circle as a path, so a suit can be one path. */
const circle = (x: number, y: number, r: number) =>
  `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`

/** Each suit drawn in a 24 × 24 box. */
export const SUIT_PATHS: Record<Suit, string> = {
  spades:
    'M12 2.5C14.6 6 21 9.6 21 14.2c0 2.6-2 4.4-4.4 4.4-1.6 0-2.9-.8-3.6-2 .3 2 1.1 3.4 2.8 4.4H8.2c1.7-1 2.5-2.4 2.8-4.4-.7 1.2-2 2-3.6 2C5 18.6 3 16.8 3 14.2 3 9.6 9.4 6 12 2.5z',
  hearts:
    'M12 20.8C9 17.8 3 14 3 9.1 3 6.2 5.1 4 7.7 4c1.9 0 3.5 1.1 4.3 2.8C12.8 5.1 14.4 4 16.3 4 18.9 4 21 6.2 21 9.1c0 4.9-6 8.7-9 11.7z',
  diamonds:
    'M12 2.2c1.9 3.4 4.6 6.6 7.6 9.8-3 3.2-5.7 6.4-7.6 9.8-1.9-3.4-4.6-6.6-7.6-9.8 3-3.2 5.7-6.4 7.6-9.8z',
  clubs: [
    circle(12, 7.4, 4.3),
    circle(7.1, 13.6, 4.3),
    circle(16.9, 13.6, 4.3),
    'M10.9 12h2.2c.2 4 1.2 6.9 3.1 9H7.8c1.9-2.1 2.9-5 3.1-9z',
  ].join(''),
}

export const RANK_NAMES = [
  'ace',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  '10',
  'jack',
  'queen',
  'king',
]

/** The card's name for screen readers, such as "queen of hearts". */
export function cardName({ rank, suit }: Card): string {
  return `${RANK_NAMES[rank - 1] ?? rank} of ${suit}`
}
