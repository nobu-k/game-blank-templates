import type { GameMeta } from '../../shared/types.ts'

/** A corner of a board: yellow pieces, blue rings, and a yellow king. */
const squares = [
  [null, 'blue', null],
  ['king', null, 'blue'],
  [null, 'yellow', null],
]

const RING =
  'M0-6.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13zm0 3a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7z'

export const meta: GameMeta = {
  title: 'Checkers',
  blurb:
    'Move diagonally and jump over your opponent’s pieces to take them. Reach the far side to crown a king.',
  order: 105,
  icon: squares.flatMap((row, y) =>
    row.map((content, x) => {
      const left = 8 + x * 16
      const top = 8 + y * 16
      const isDark = (x + y) % 2 === 1
      return (
        <g key={`${x}${y}`}>
          <rect
            x={left}
            y={top}
            width="16"
            height="16"
            fill={isDark ? '#172632' : '#324b60'}
          />
          {content === 'yellow' && (
            <circle
              cx={left + 8}
              cy={top + 8}
              r="6.5"
              fill="var(--yellow)"
            />
          )}
          {content === 'blue' && (
            <path
              d={RING}
              transform={`translate(${left + 8} ${top + 8})`}
              fill="var(--blue)"
              fillRule="evenodd"
            />
          )}
          {content === 'king' && (
            <>
              <circle
                cx={left + 8}
                cy={top + 8}
                r="6.5"
                fill="var(--yellow)"
              />
              <path
                d="M-3.2 2.2-3.6-1.8-1.7-.2 0-3 1.7-.2 3.6-1.8 3.2 2.2z"
                transform={`translate(${left + 8} ${top + 8})`}
                fill="var(--yellow-ink)"
              />
            </>
          )}
        </g>
      )
    }),
  ),
  load: () => import('./App.tsx'),
}
