import type { GameMeta } from '../../shared/types.ts'

const COVERED = '#4c6a84'
const REVEALED = '#dde5eb'

/** A corner of a game: covered squares, numbers and a flag on a mine. */
const squares = [
  ['', '', ''],
  ['flag', '2', ''],
  ['1', '1', ''],
]
const NUMBER_COLORS: Record<string, string> = { '1': '#1f5fd1', '2': '#1d7d3a' }

export const meta: GameMeta = {
  title: 'Minesweeper',
  blurb: 'Find the hidden mines. Each number tells how many touch its square.',
  order: 70,
  icon: squares.flatMap((row, y) =>
    row.map((content, x) => {
      const left = 8 + x * 16
      const top = 8 + y * 16
      const isRevealed = content !== '' && content !== 'flag'
      return (
        <g key={`${x}${y}`}>
          <rect
            x={left}
            y={top}
            width="15"
            height="15"
            rx="3"
            fill={isRevealed ? REVEALED : COVERED}
          />
          {isRevealed && (
            <text
              x={left + 7.5}
              y={top + 11.5}
              fill={NUMBER_COLORS[content]}
              fontSize="11.5"
              fontWeight="800"
              fontFamily="system-ui, sans-serif"
              textAnchor="middle"
            >
              {content}
            </text>
          )}
          {content === 'flag' && (
            <>
              <path
                d={`M${left + 5.6} ${top + 2.5}h1.8v9h-1.8zM${left + 3} ${top + 11}h7.4v2h-7.4z`}
                fill="#f2f5f7"
              />
              <path
                d={`M${left + 7.4} ${top + 2.5}l5.4 3-5.4 3z`}
                fill="#ee5a52"
              />
            </>
          )}
        </g>
      )
    }),
  ),
  load: () => import('./App.tsx'),
}
