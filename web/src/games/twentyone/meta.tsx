import type { GameMeta } from '../../shared/types.ts'
import { SUIT_PATHS } from './cards.ts'

/** Two cards fanned out: a king of hearts behind an ace of spades. */
const cards = [
  { label: 'K', suit: SUIT_PATHS.hearts, fill: '--red', ink: '--red-ink', turn: -11 },
  { label: 'A', suit: SUIT_PATHS.spades, fill: '#3a4f61', ink: '#16242f', turn: 9 },
]

export const meta: GameMeta = {
  title: 'Twenty-One',
  blurb:
    'Draw cards to get closer to 21 than the dealer without going over, and win chips.',
  order: 95,
  icon: cards.map(({ label, suit, fill, ink, turn }, index) => {
    const color = (value: string) =>
      value.startsWith('--') ? `var(${value})` : value
    return (
      <g key={label} transform={`rotate(${turn} 32 54)`}>
        <rect
          x={index === 0 ? 11 : 23}
          y="11"
          width="30"
          height="42"
          rx="4"
          fill="var(--white)"
          stroke="#0d161d"
          strokeOpacity="0.35"
        />
        <text
          x={index === 0 ? 14.5 : 26.5}
          y="22"
          fontSize="10"
          fontWeight="800"
          fill={color(ink)}
        >
          {label}
        </text>
        <path
          d={suit}
          transform={`translate(${index === 0 ? 17 : 29} 24) scale(0.75)`}
          fill={color(fill)}
          stroke={color(ink)}
          strokeWidth="1.2"
          paintOrder="stroke"
        />
      </g>
    )
  }),
  load: () => import('./App.tsx'),
}
