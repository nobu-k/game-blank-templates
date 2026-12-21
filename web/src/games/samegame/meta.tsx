import type { GameMeta } from '../../shared/types.ts'

const tiles = [
  ['--red', '--red', '--yellow'],
  ['--blue', '--red', '--yellow'],
  ['--blue', '--green', '--green'],
]

export const meta: GameMeta = {
  title: 'SameGame',
  blurb: 'Remove groups of matching tiles. The bigger the group, the more points.',
  order: 80,
  icon: tiles.flatMap((row, y) =>
    row.map((color, x) => (
      <rect
        key={`${x}${y}`}
        x={8 + x * 16}
        y={8 + y * 16}
        width="15"
        height="15"
        rx="3.5"
        fill={`var(${color})`}
      />
    )),
  ),
  load: () => import('./App.tsx'),
}
