import type { GameMeta } from '../../shared/types.ts'

// A plus of lights that are on, as one press leaves it on a dark board.
const lights = [
  [false, true, false],
  [true, true, true],
  [false, true, false],
]

export const meta: GameMeta = {
  title: 'Lights Out',
  blurb: 'Pressing a light switches it and its neighbors. Switch them all off.',
  order: 10,
  icon: lights.flatMap((row, y) =>
    row.map((lit, x) => (
      <g key={`${x}${y}`}>
        <rect
          x={8 + x * 16}
          y={8 + y * 16}
          width="15"
          height="15"
          rx="3.5"
          fill={lit ? 'var(--yellow)' : 'var(--board-line)'}
        />
        <circle
          cx={15.5 + x * 16}
          cy={15.5 + y * 16}
          r="3.25"
          fill={lit ? '#fffbea' : 'none'}
          stroke={lit ? 'none' : '#5f7a8f'}
          strokeWidth="1.5"
        />
      </g>
    )),
  ),
  load: () => import('./App.tsx'),
}
