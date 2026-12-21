import type { GameMeta } from '../../shared/types.ts'

/** From the tail to the neck, as column, row and size. */
const body = [
  [0, 0, 0.7],
  [1, 0, 0.85],
  [2, 0, 1],
  [3, 0, 1],
  [3, 1, 1],
  [3, 2, 1],
]

const x = (col: number) => 6.5 + col * 13
const y = (row: number) => 13 + row * 13

export const meta: GameMeta = {
  title: 'Snake',
  blurb: 'Steer the snake to the apples. Each one makes it longer, and faster.',
  order: 50,
  icon: (
    <>
      {body.map(([col, row, size]) => (
        <rect
          key={`${col}${row}`}
          x={x(col) + 6 - 6 * size}
          y={y(row) + 6 - 6 * size}
          width={12 * size}
          height={12 * size}
          rx={3.6 * size}
          fill="var(--green)"
        />
      ))}
      {/* The head, looking left at the apple */}
      <rect
        x={x(2)}
        y={y(2)}
        width="12"
        height="12"
        rx="5"
        fill="var(--green)"
      />
      <circle cx={x(2) + 4} cy={y(2) + 3.6} r="2" fill="#fff" />
      <circle cx={x(2) + 4} cy={y(2) + 8.4} r="2" fill="#fff" />
      <circle cx={x(2) + 3.2} cy={y(2) + 3.6} r="1" fill="var(--board)" />
      <circle cx={x(2) + 3.2} cy={y(2) + 8.4} r="1" fill="var(--board)" />
      <circle cx={x(0) + 6} cy={y(2) + 6.8} r="5.4" fill="var(--red)" />
      <path
        d={`M${x(0) + 6} ${y(2) + 2}c0-1.4.4-2.4 1.2-3.2`}
        stroke="var(--yellow-ink)"
        strokeWidth="1.3"
        strokeLinecap="round"
        fill="none"
      />
      <ellipse
        cx={x(0) + 9}
        cy={y(2) - 0.4}
        rx="2.4"
        ry="1.2"
        transform={`rotate(-25 ${x(0) + 9} ${y(2) - 0.4})`}
        fill="var(--green)"
      />
    </>
  ),
  load: () => import('./App.tsx'),
}
