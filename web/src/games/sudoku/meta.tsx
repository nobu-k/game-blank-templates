import type { GameMeta } from '../../shared/types.ts'

// One box of a grid being filled in: digits from the puzzle in white, the
// player's own in blue, and the selected cell in yellow.
const cells = [
  ['4', '--white'],
  ['', ''],
  ['7', '--white'],
  ['', ''],
  ['2', 'selected'],
  ['9', '--blue'],
  ['8', '--white'],
  ['1', '--blue'],
  ['', ''],
]

export const meta: GameMeta = {
  title: 'Sudoku',
  blurb: 'Fill the grid so that every row, column and box holds the digits 1 to 9 once.',
  order: 130,
  icon: cells.map(([digit, color], index) => {
    const x = 8 + (index % 3) * 16
    const y = 8 + Math.floor(index / 3) * 16
    const isSelected = color === 'selected'
    return (
      <g key={index}>
        <rect
          x={x}
          y={y}
          width="15"
          height="15"
          rx="3"
          fill={isSelected ? 'var(--yellow)' : 'var(--board-line)'}
        />
        {digit && (
          <text
            x={x + 7.5}
            y={y + 8}
            fill={isSelected ? 'var(--board)' : `var(${color})`}
            fontSize="11"
            fontWeight="800"
            textAnchor="middle"
            dominantBaseline="central"
          >
            {digit}
          </text>
        )}
      </g>
    )
  }),
  load: () => import('./App.tsx'),
}
