import type { GameMeta } from '../../shared/types.ts'

// Two 2s about to become a 4, next to an 8: the game in one picture.
const tiles = [
  { value: 2, x: 0, y: 0, fill: 'color-mix(in srgb, var(--blue) 62%, white)' },
  { value: 2, x: 1, y: 0, fill: 'color-mix(in srgb, var(--blue) 62%, white)' },
  { value: 4, x: 0, y: 1, fill: 'var(--blue)' },
  { value: 8, x: 1, y: 1, fill: 'color-mix(in srgb, var(--green) 62%, white)' },
]

export const meta: GameMeta = {
  title: 'Doubles',
  blurb: 'Slide the tiles so that equal numbers meet and double. Can you make 1024?',
  order: 90,
  icon: tiles.map(({ value, x, y, fill }) => (
    <g key={`${x}${y}`}>
      <rect
        x={8 + x * 25}
        y={8 + y * 25}
        width="23"
        height="23"
        rx="5"
        style={{ fill }}
      />
      <text
        x={19.5 + x * 25}
        y={20 + y * 25}
        fill="#16242f"
        fontSize="14"
        fontWeight="800"
        fontFamily="system-ui, sans-serif"
        textAnchor="middle"
        dominantBaseline="central"
      >
        {value}
      </text>
    </g>
  )),
  load: () => import('./App.tsx'),
}
