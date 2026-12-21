import type { GameMeta } from '../../shared/types.ts'

// Partway through: two discs on the left peg, one in the middle, and the
// smallest on its way to the right peg.
const discs = [
  { peg: 0, level: 0, width: 19, fill: 'var(--green)' },
  { peg: 0, level: 1, width: 15, fill: 'var(--blue)' },
  { peg: 1, level: 0, width: 11.5, fill: 'var(--yellow)' },
  { peg: 2, level: 4, width: 8.5, fill: 'var(--red)' },
]

const pegX = (peg: number) => 13 + peg * 19

export const meta: GameMeta = {
  title: 'Towers',
  blurb:
    'Move the tower to the right peg, one disc at a time, never a disc on a smaller one.',
  order: 38,
  icon: (
    <>
      <rect x="3" y="50" width="58" height="6" rx="2" fill="#3b5568" />
      {[0, 1, 2].map((peg) => (
        <rect
          key={peg}
          x={pegX(peg) - 1.5}
          y="24"
          width="3"
          height="26"
          rx="1.5"
          fill="#8ba3b3"
        />
      ))}
      {discs.map(({ peg, level, width, fill }) => (
        <rect
          key={fill}
          x={pegX(peg) - width / 2}
          y={43.5 - level * 7}
          width={width}
          height="6.5"
          rx="3.25"
          fill={fill}
        />
      ))}
    </>
  ),
  load: () => import('./App.tsx'),
}
