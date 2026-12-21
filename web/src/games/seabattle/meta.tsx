import type { GameMeta } from '../../shared/types.ts'

// A corner of the enemy grid: a ship with one square hit, and two misses.
const cell = (col: number, row: number) => ({
  x: 8 + col * 12,
  y: 8 + row * 12,
})

export const meta: GameMeta = {
  title: 'Sea Battle',
  blurb:
    'Hide your fleet and take turns firing at the computer’s. Sink all its ships before it sinks yours.',
  order: 85,
  icon: (
    <>
      {Array.from({ length: 16 }, (_, index) => {
        const { x, y } = cell(index % 4, Math.floor(index / 4))
        return (
          <rect
            key={index}
            x={x}
            y={y}
            width="11"
            height="11"
            rx="2.5"
            fill="var(--board-line)"
          />
        )
      })}
      <path
        d="M10.5 22.5h27q4 0 6.5 5.5q-2.5 5.5-6.5 5.5h-27q-1.5 0-1.5-1.5v-8q0-1.5 1.5-1.5z"
        fill="var(--white)"
      />
      <circle cx="13.5" cy="28" r="1.6" fill="#7f97aa" />
      <circle cx="25.5" cy="28" r="1.6" fill="#7f97aa" />
      <circle cx="37.5" cy="28" r="4.6" fill="var(--red)" />
      <path
        d="M35.4 25.9l4.2 4.2m0-4.2-4.2 4.2"
        stroke="var(--red-ink)"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
      <circle
        cx="49.5"
        cy="16"
        r="2.4"
        fill="none"
        stroke="#a9bccb"
        strokeWidth="1.4"
      />
      <circle
        cx="25.5"
        cy="52"
        r="2.4"
        fill="none"
        stroke="#a9bccb"
        strokeWidth="1.4"
      />
      <g
        fill="none"
        stroke="var(--yellow)"
        strokeWidth="1.4"
        strokeLinecap="round"
      >
        <circle cx="49.5" cy="52" r="3.6" />
        <path d="M49.5 45.5v2.6m0 7.8v2.6m-6.5-6.5h2.6m7.8 0h2.6" />
      </g>
    </>
  ),
  load: () => import('./App.tsx'),
}
