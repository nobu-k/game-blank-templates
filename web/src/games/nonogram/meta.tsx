import type { GameMeta } from '../../shared/types.ts'

// A small puzzle, solved: numbers on top and on the left, filled squares,
// and crosses on the two squares that stay empty.
const picture = ['.##', '###', '##.']
const rowClues = ['2', '3', '2']
const colClues = ['2', '3', '2']

const ORIGIN = 21
const STEP = 13

export const meta: GameMeta = {
  title: 'Nonogram',
  blurb: 'Fill in squares so each row and column matches its numbers, and a picture appears.',
  order: 135,
  icon: (
    <g fontSize="10" fontWeight="800" textAnchor="middle" fill="var(--white)">
      {colClues.map((clue, x) => (
        <text key={`c${x}`} x={ORIGIN + x * STEP + 6} y={ORIGIN - 5}>
          {clue}
        </text>
      ))}
      {rowClues.map((clue, y) => (
        <text key={`r${y}`} x={ORIGIN - 7} y={ORIGIN + y * STEP + 9.5}>
          {clue}
        </text>
      ))}
      {picture.flatMap((line, y) =>
        [...line].map((symbol, x) => {
          const left = ORIGIN + x * STEP
          const top = ORIGIN + y * STEP
          return symbol === '#' ? (
            <rect
              key={`${x}${y}`}
              x={left}
              y={top}
              width="12"
              height="12"
              rx="2"
              fill="var(--green)"
            />
          ) : (
            <g key={`${x}${y}`}>
              <rect
                x={left}
                y={top}
                width="12"
                height="12"
                rx="2"
                fill="#22374a"
              />
              <path
                d={`M${left + 3.5} ${top + 3.5}l5 5m0-5-5 5`}
                stroke="#8aa2b5"
                strokeWidth="1.6"
                strokeLinecap="round"
              />
            </g>
          )
        }),
      )}
    </g>
  ),
  load: () => import('./App.tsx'),
}
