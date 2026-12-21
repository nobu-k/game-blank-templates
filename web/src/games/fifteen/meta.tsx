import type { GameMeta } from '../../shared/types.ts'

// The last move of an 8 Puzzle: tile 8 is about to slide into the gap.
const rows = [
  { color: '--red', tiles: [1, 2, 3] },
  { color: '--yellow', tiles: [4, 5, 6] },
  { color: '--blue', tiles: [7, 0, 8] },
]

export const meta: GameMeta = {
  title: '15 Puzzle',
  blurb: 'Slide the numbered tiles back into order, using the one empty space.',
  order: 40,
  icon: rows.flatMap(({ color, tiles }, y) =>
    tiles.map((tile, x) =>
      tile === 0 ? (
        <rect
          key={tile}
          x={8 + x * 16}
          y={8 + y * 16}
          width="15"
          height="15"
          rx="3.5"
          fill="var(--board-line)"
        />
      ) : (
        <g key={tile}>
          <rect
            x={8 + x * 16}
            y={8 + y * 16}
            width="15"
            height="15"
            rx="3.5"
            fill={`var(${color})`}
          />
          <text
            x={15.5 + x * 16}
            y={16 + y * 16}
            fill="#16242f"
            fontSize="10"
            fontWeight="800"
            textAnchor="middle"
            dominantBaseline="central"
          >
            {tile}
          </text>
        </g>
      ),
    ),
  ),
  load: () => import('./App.tsx'),
}
