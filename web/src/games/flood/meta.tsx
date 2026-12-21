import type { GameMeta } from '../../shared/types.ts'

// A small board: the blue region from the top-left corner has its outline.
const colors = [
  ['--blue', '--blue', '--blue', '--yellow'],
  ['--green', '--red', '--blue', '--yellow'],
  ['--blue', '--blue', '--blue', '--green'],
  ['--yellow', '--purple', '--green', '--red'],
]
const region = ['0,0', '1,0', '2,0', '2,1', '0,2', '1,2', '2,2']
const outline = 'M8 8H44V44H8V32H32V20H8Z'

export const meta: GameMeta = {
  title: 'Flood',
  blurb: 'Pick colors to flood the board from the top-left corner. Fill it within the moves.',
  order: 55,
  icon: (
    <>
      {colors.flatMap((row, y) =>
        row.map((color, x) => {
          const isRegion = region.includes(`${x},${y}`)
          const inset = isRegion ? 0 : 1
          return (
            <rect
              key={`${x}${y}`}
              x={8 + x * 12 + inset}
              y={8 + y * 12 + inset}
              width={12 - 2 * inset}
              height={12 - 2 * inset}
              rx={isRegion ? 0 : 2.5}
              fill={`var(${color})`}
            />
          )
        }),
      )}
      <path
        d={outline}
        fill="none"
        stroke="rgb(13 22 29 / 0.75)"
        strokeWidth="4"
        strokeLinejoin="round"
      />
      <path
        d={outline}
        fill="none"
        stroke="#fff"
        strokeWidth="1.75"
        strokeLinejoin="round"
      />
    </>
  ),
  load: () => import('./App.tsx'),
}
