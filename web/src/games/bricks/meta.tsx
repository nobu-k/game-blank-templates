import type { GameMeta } from '../../shared/types.ts'

/** Three rows of the wall, by color, with two bricks already broken. */
const rows = [
  ['--red', '--red', '--red', '--red'],
  ['--yellow', '', '--yellow', '--yellow'],
  ['--blue', '--blue', '', '--blue'],
]

export const meta: GameMeta = {
  title: 'Bricks',
  blurb: 'Bounce the ball off your paddle and break every brick in the wall.',
  order: 110,
  icon: (
    <>
      {rows.flatMap((row, y) =>
        row.map(
          (color, x) =>
            color && (
              <rect
                key={`${x}${y}`}
                x={5 + x * 14}
                y={9 + y * 8.5}
                width="12"
                height="6.5"
                rx="1.6"
                fill={`var(${color})`}
              />
            ),
        ),
      )}
      <path
        d="M24.5 40.5 34 30"
        stroke="#f2f5f7"
        strokeWidth="2"
        strokeLinecap="round"
        strokeDasharray="0 4.5"
        opacity="0.6"
      />
      <circle cx="21.5" cy="45" r="3.6" fill="#f2f5f7" />
      <rect x="10" y="51" width="24" height="5" rx="2.5" fill="#f2f5f7" />
    </>
  ),
  load: () => import('./App.tsx'),
}
