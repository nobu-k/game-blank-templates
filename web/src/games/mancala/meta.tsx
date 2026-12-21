import type { GameMeta } from '../../shared/types.ts'

// A small board: a store at each end, two rows of three pits, and stones.
const pits = [
  { x: 23, y: 23, stones: 2 },
  { x: 32, y: 23, stones: 0 },
  { x: 41, y: 23, stones: 3 },
  { x: 23, y: 41, stones: 1 },
  { x: 32, y: 41, stones: 4 },
  { x: 41, y: 41, stones: 2 },
]

/** Where the stones sit in a pit, around its middle. */
const spots = [
  [-1.6, -1.2],
  [1.7, 0.4],
  [-0.9, 2],
  [0.6, -2.4],
]

export const meta: GameMeta = {
  title: 'Mancala',
  blurb:
    'Sow stones around the board, one pit at a time. Land in your store to go again, and fill it the most.',
  order: 75,
  icon: (
    <>
      <rect
        x="5"
        y="15"
        width="54"
        height="34"
        rx="9"
        fill="var(--board-line)"
      />
      <rect
        x="8"
        y="18"
        width="8"
        height="28"
        rx="4"
        fill="rgb(0 0 0 / 0.35)"
        stroke="var(--purple)"
        strokeWidth="1.5"
      />
      <rect
        x="48"
        y="18"
        width="8"
        height="28"
        rx="4"
        fill="rgb(0 0 0 / 0.35)"
        stroke="var(--green)"
        strokeWidth="1.5"
      />
      {[0, 1, 2, 3, 4].map((stone) => (
        <circle
          key={stone}
          cx={52 + (stone % 2 ? 1.3 : -1.3)}
          cy={38 - stone * 3}
          r="1.7"
          fill="var(--white)"
        />
      ))}
      <circle cx="12" cy="34" r="1.7" fill="var(--white)" />
      <circle cx="12" cy="30" r="1.7" fill="var(--white)" />
      {pits.map(({ x, y, stones }) => (
        <g key={`${x} ${y}`}>
          <circle cx={x} cy={y} r="4.6" fill="rgb(0 0 0 / 0.35)" />
          {spots.slice(0, stones).map(([dx, dy], stone) => (
            <circle
              key={stone}
              cx={x + dx}
              cy={y + dy}
              r="1.5"
              fill="var(--white)"
            />
          ))}
        </g>
      ))}
    </>
  ),
  load: () => import('./App.tsx'),
}
