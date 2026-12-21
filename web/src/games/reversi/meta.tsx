import type { GameMeta } from '../../shared/types.ts'

/** A corner of a game: solid yellow discs, purple rings, and a move to make. */
const squares = [
  ['yellow', 'purple', null],
  ['purple', 'yellow', 'yellow'],
  ['move', 'purple', 'yellow'],
]

export const meta: GameMeta = {
  title: 'Reversi',
  blurb: 'Trap your opponent’s discs between yours to flip them. Most discs wins.',
  order: 100,
  icon: squares.flatMap((row, y) =>
    row.map((content, x) => {
      const left = 8 + x * 16
      const top = 8 + y * 16
      return (
        <g key={`${x}${y}`}>
          <rect
            x={left}
            y={top}
            width="15"
            height="15"
            rx="3"
            fill="var(--board-line)"
          />
          {content === 'yellow' && (
            <circle
              cx={left + 7.5}
              cy={top + 7.5}
              r="5.75"
              fill="var(--yellow)"
            />
          )}
          {content === 'purple' && (
            <circle
              cx={left + 7.5}
              cy={top + 7.5}
              r="4.4"
              fill="none"
              stroke="var(--purple)"
              strokeWidth="2.9"
            />
          )}
          {content === 'move' && (
            <circle
              cx={left + 7.5}
              cy={top + 7.5}
              r="2"
              fill="var(--yellow)"
              opacity="0.6"
            />
          )}
        </g>
      )
    }),
  ),
  load: () => import('./App.tsx'),
}
