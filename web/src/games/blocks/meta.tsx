import type { GameMeta } from '../../shared/types.ts'

/** Column, row and color of each block, in a well five blocks wide. */
const blocks: [number, number, string][] = [
  // The piece on its way down
  [1, 0, '--yellow'],
  [2, 0, '--yellow'],
  [3, 0, '--yellow'],
  [2, 1, '--yellow'],
  // The pile, with a gap the piece fits in
  [0, 3, '--red'],
  [0, 4, '--red'],
  [1, 4, '--blue'],
  [3, 4, '--green'],
  [4, 2, '--purple'],
  [4, 3, '--purple'],
  [4, 4, '--purple'],
]

const x = (col: number) => 5 + col * 11
const y = (row: number) => 5 + row * 11

export const meta: GameMeta = {
  title: 'Falling Blocks',
  blurb: 'Turn and move the falling pieces to fill whole rows before the pile reaches the top.',
  order: 120,
  icon: (
    <>
      {blocks.map(([col, row, color]) => (
        <rect
          key={`${col}${row}`}
          x={x(col)}
          y={y(row)}
          width="10"
          height="10"
          rx="2"
          fill={`var(${color})`}
        />
      ))}
    </>
  ),
  load: () => import('./App.tsx'),
}
