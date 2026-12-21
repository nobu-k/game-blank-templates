import type { GameMeta } from '../../shared/types.ts'

/** A small maze, four squares wide, of 12 units each. */
const WALLS =
  'M8 8H56M8 20H20M20 32H32M32 44H44M8 56H56M8 8V56M20 32V44M32 8V32M32 44V56M44 20V44M56 8V56'

/** The squares walked so far, from the top-left corner. */
const TRAIL = [
  [0, 0],
  [1, 0],
  [1, 1],
]

export const meta: GameMeta = {
  title: 'Maze',
  blurb: 'Find the way from the top left to the flag. Every round has a new maze.',
  order: 58,
  icon: (
    <>
      {TRAIL.map(([col, row]) => (
        <rect
          key={`${col}${row}`}
          x={8 + col * 12}
          y={8 + row * 12}
          width="12"
          height="12"
          fill="var(--blue)"
          opacity="0.35"
        />
      ))}
      <rect x="46" y="46" width="8" height="8" rx="1.6" fill="var(--green)" />
      <path
        d="M48.4 47.6h1v5h-1zM49.4 47.6l3.2 1.3-3.2 1.3z"
        fill="var(--green-ink)"
      />
      <path
        d={WALLS}
        fill="none"
        stroke="#dbe5eb"
        strokeWidth="2.6"
        strokeLinecap="round"
      />
      <circle
        cx="26"
        cy="26"
        r="3.6"
        fill="var(--yellow)"
        stroke="var(--yellow-ink)"
        strokeWidth="0.8"
      />
    </>
  ),
  load: () => import('./App.tsx'),
}
