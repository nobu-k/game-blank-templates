import type { GameMeta } from '../../shared/types.ts'

// Two boxes claimed, one by each player, and the last line of a third box
// about to be drawn.
const across = [
  [0, 0],
  [1, 0],
  [0, 1],
  [1, 1],
  [0, 2],
]
const down = [
  [0, 0],
  [1, 0],
  [2, 0],
  [0, 1],
  [2, 1],
]

const at = (n: number) => 10 + n * 22

export const meta: GameMeta = {
  title: 'Dots and Boxes',
  blurb:
    'Take turns joining dots. Close a box to claim it and draw again: most boxes wins.',
  order: 65,
  icon: (
    <>
      <rect x="13" y="13" width="16" height="16" rx="2.5" fill="var(--blue)" />
      <circle cx="21" cy="21" r="4.2" fill="var(--blue-ink)" />
      <rect x="35" y="13" width="16" height="16" rx="2.5" fill="var(--red)" />
      <path d="M43 16.5 47.5 25h-9z" fill="var(--red-ink)" />
      <g stroke="var(--white)" strokeWidth="2.6" strokeLinecap="round">
        {across.map(([col, row]) => (
          <path key={`a${col}${row}`} d={`M${at(col)} ${at(row)}h22`} />
        ))}
        {down.map(([col, row]) => (
          <path key={`d${col}${row}`} d={`M${at(col)} ${at(row)}v22`} />
        ))}
      </g>
      <path
        d={`M${at(1)} ${at(1)}v22`}
        stroke="var(--blue)"
        strokeOpacity="0.6"
        strokeWidth="2.6"
        strokeLinecap="round"
      />
      <g fill="var(--white)">
        {[0, 1, 2].flatMap((row) =>
          [0, 1, 2].map((col) => (
            <circle key={`${col}${row}`} cx={at(col)} cy={at(row)} r="3" />
          )),
        )}
      </g>
    </>
  ),
  load: () => import('./App.tsx'),
}
