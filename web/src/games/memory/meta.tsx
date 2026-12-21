import type { GameMeta } from '../../shared/types.ts'
import { PICTURES } from './pictures.ts'

const heart = PICTURES[6]

/** Two cards face down, and a pair of hearts that was found. */
const cards = [
  { x: 7, y: 7, isUp: true },
  { x: 33, y: 7, isUp: false },
  { x: 7, y: 33, isUp: false },
  { x: 33, y: 33, isUp: true },
]

export const meta: GameMeta = {
  title: 'Memory',
  blurb:
    'Turn over two cards at a time and find all the pairs in as few turns as you can.',
  order: 30,
  icon: cards.map(({ x, y, isUp }) =>
    isUp ? (
      <g key={`${x}${y}`}>
        <rect x={x} y={y} width="24" height="24" rx="4" fill="var(--white)" />
        <path
          d={heart.path}
          transform={`translate(${x + 3} ${y + 3}) scale(0.75)`}
          fill="var(--red)"
          stroke="var(--red-ink)"
          strokeWidth="3"
          strokeLinejoin="round"
          paintOrder="stroke"
        />
      </g>
    ) : (
      <g key={`${x}${y}`}>
        <rect x={x} y={y} width="24" height="24" rx="4" fill="#2a5d94" />
        <rect
          x={x + 3}
          y={y + 3}
          width="18"
          height="18"
          rx="2"
          fill="none"
          stroke="#8fb6e3"
          strokeOpacity="0.45"
        />
        <path
          d={`M${x + 12} ${y + 7}l5 5-5 5-5-5z`}
          fill="#8fb6e3"
          fillOpacity="0.55"
        />
      </g>
    ),
  ),
  load: () => import('./App.tsx'),
}
