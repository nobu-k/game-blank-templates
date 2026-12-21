import type { GameMeta } from '../../shared/types.ts'

// The cross-shaped board at the start: a peg in every hole but the center.
const holes = Array.from({ length: 49 }, (_, i) => ({
  col: i % 7,
  row: Math.floor(i / 7),
})).filter(
  ({ col, row }) => (col >= 2 && col <= 4) || (row >= 2 && row <= 4),
)

export const meta: GameMeta = {
  title: 'Peg Solitaire',
  blurb: 'Jump a peg over another to take it off the board. Leave just one.',
  order: 45,
  icon: (
    <>
      <g fill="var(--board-line)">
        <rect x="4" y="20" width="56" height="24" rx="5" />
        <rect x="20" y="4" width="24" height="56" rx="5" />
      </g>
      {holes.map(({ col, row }) =>
        col === 3 && row === 3 ? (
          <circle key="center" cx="32" cy="32" r="2.25" fill="#0b151d" />
        ) : (
          <circle
            key={`${col},${row}`}
            cx={8 + col * 8}
            cy={8 + row * 8}
            r="3"
            fill="var(--red)"
          />
        ),
      )}
    </>
  ),
  load: () => import('./App.tsx'),
}
