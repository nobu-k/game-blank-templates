import type { GameMeta } from '../../shared/types.ts'

/** Three balloons over a word with one letter still to find. */
const balloons = [
  { x: 19, y: 15, color: '--red' },
  { x: 45, y: 15, color: '--blue' },
  { x: 32, y: 11, color: '--yellow' },
]
const tiles = ['C', '', 'T']

export const meta: GameMeta = {
  title: 'Word Guess',
  blurb:
    'Find the hidden word one letter at a time, before all the balloons pop.',
  order: 25,
  icon: (
    <>
      {balloons.map(({ x, y }) => (
        <path
          key={`string ${x}`}
          d={`M${x} ${y + 10}Q${x + (32 - x) * 0.25} ${y + 18} 32 35`}
          fill="none"
          stroke="#ffffff"
          strokeOpacity="0.6"
          strokeWidth="1"
        />
      ))}
      {balloons.map(({ x, y, color }) => (
        <ellipse
          key={x}
          cx={x}
          cy={y}
          rx="8.5"
          ry="10"
          fill={`var(${color})`}
        />
      ))}
      {tiles.map((letter, index) => {
        const x = 8 + index * 17
        return (
          <g key={index}>
            <rect
              x={x}
              y="39"
              width="14"
              height="18"
              rx="2.5"
              fill="#ffffff"
              fillOpacity={letter ? 0.16 : 0.06}
            />
            <rect x={x} y="55" width="14" height="2" fill="var(--white)" />
            {letter && (
              <text
                x={x + 7}
                y="52.5"
                fontSize="13"
                fontWeight="800"
                textAnchor="middle"
                fill="var(--white)"
              >
                {letter}
              </text>
            )}
          </g>
        )
      })}
    </>
  ),
  load: () => import('./App.tsx'),
}
