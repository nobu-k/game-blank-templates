import type { GameMeta } from '../../shared/types.ts'

// Red has four in a row diagonally, and those spaces light up as in the game.
const drawing = [
  '. . . . . . .',
  '. . . . . . .',
  '. . . . R . .',
  '. . . R Y . .',
  '. . R Y Y . Y',
  '. R Y R Y R .',
]
const lit = ['1,5', '2,4', '3,3', '4,2']

export const meta: GameMeta = {
  title: 'Four in a Row',
  blurb:
    'Drop discs into the grid and line up four before the computer or a friend does.',
  order: 60,
  icon: drawing.flatMap((line, row) =>
    line.split(' ').map((char, col) => {
      const x = 4.5 + col * 8
      const y = 8.5 + row * 8
      const isLit = lit.includes(`${col},${row}`)
      return (
        <g key={`${col},${row}`}>
          <rect
            x={x}
            y={y}
            width="7"
            height="7"
            rx="1.6"
            style={{
              fill: isLit
                ? 'color-mix(in srgb, var(--red) 45%, var(--board-line))'
                : 'var(--board-line)',
            }}
          />
          {char === 'R' && (
            <circle
              cx={x + 3.5}
              cy={y + 3.5}
              r="2.9"
              fill="var(--red)"
              stroke={isLit ? '#fff' : 'none'}
              strokeWidth="0.7"
            />
          )}
          {char === 'Y' && (
            <rect
              x={x + 0.85}
              y={y + 0.85}
              width="5.3"
              height="5.3"
              rx="1.2"
              fill="var(--yellow)"
            />
          )}
        </g>
      )
    }),
  ),
  load: () => import('./App.tsx'),
}
