import type { GameMeta } from '../../shared/types.ts'

// X has three in a row diagonally, and those squares light up as in the game.
const marks = ['X', 'O', null, null, 'X', null, 'O', null, 'X']
const lit = [0, 4, 8]

export const meta: GameMeta = {
  title: 'Tic-Tac-Toe',
  blurb: 'Get three in a row before the computer or a friend does.',
  order: 20,
  icon: marks.map((mark, square) => {
    const x = 8 + (square % 3) * 16
    const y = 8 + Math.floor(square / 3) * 16
    const isLit = lit.includes(square)
    const color = mark === 'X' ? 'red' : 'blue'
    const stroke = isLit ? `var(--${color}-ink)` : `var(--${color})`
    return (
      <g
        key={square}
        fill="none"
        stroke={stroke}
        strokeWidth="2.25"
        strokeLinecap="round"
      >
        <rect
          x={x}
          y={y}
          width="15"
          height="15"
          rx="3.5"
          stroke="none"
          fill={isLit ? 'var(--red)' : 'var(--board-line)'}
        />
        {mark === 'X' && (
          <path d={`M${x + 4.5} ${y + 4.5}l6 6m0-6-6 6`} />
        )}
        {mark === 'O' && <circle cx={x + 7.5} cy={y + 7.5} r="3.6" />}
      </g>
    )
  }),
  load: () => import('./App.tsx'),
}
