import type { GameMeta } from '../../shared/types.ts'

const COLORS = ['--red', '--yellow', '--blue', '--green', '--purple', '--white']

/** Three guesses at the code red, purple, white, blue: the last one cracks it. */
const rows = [
  { guess: [0, 2, 2, 1], right: 1, wrong: 1 },
  { guess: [3, 0, 5, 2], right: 2, wrong: 1 },
  { guess: [0, 4, 5, 2], right: 4, wrong: 0 },
]

const marker = (x: number, y: number, kind: 'right' | 'wrong' | 'none') =>
  kind === 'right' ? (
    <circle key={`${x}${y}`} cx={x} cy={y} r="2.2" fill="var(--white)" />
  ) : kind === 'wrong' ? (
    <circle
      key={`${x}${y}`}
      cx={x}
      cy={y}
      r="1.7"
      fill="none"
      stroke="var(--white)"
      strokeWidth="1.1"
    />
  ) : (
    <circle
      key={`${x}${y}`}
      cx={x}
      cy={y}
      r="1"
      fill="#ffffff"
      fillOpacity="0.25"
    />
  )

export const meta: GameMeta = {
  title: 'Code Breaker',
  blurb:
    'Crack the hidden code of four colors. After each guess, markers tell you how close you came.',
  order: 35,
  icon: rows.map(({ guess, right, wrong }, row) => {
    const y = 15 + row * 17
    const kinds = [0, 1, 2, 3].map((index) =>
      index < right ? 'right' : index < right + wrong ? 'wrong' : 'none',
    ) as ('right' | 'wrong' | 'none')[]
    return (
      <g key={row}>
        {guess.map((color, index) => (
          <circle
            key={index}
            cx={8 + index * 11.5}
            cy={y}
            r="4.8"
            fill={`var(${COLORS[color]})`}
          />
        ))}
        {kinds.map((kind, index) =>
          marker(
            53.5 + (index % 2) * 6,
            y - 3 + Math.floor(index / 2) * 6,
            kind,
          ),
        )}
      </g>
    )
  }),
  load: () => import('./App.tsx'),
}
