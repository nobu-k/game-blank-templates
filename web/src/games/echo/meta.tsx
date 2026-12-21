import type { GameMeta } from '../../shared/types.ts'
import { PADS } from './pads.ts'

/** The pad that is lit in the picture. */
const LIT = 1

export const meta: GameMeta = {
  title: 'Echo',
  blurb: 'Watch the pads light up, then play them back. Each round adds one more.',
  order: 15,
  icon: PADS.map(({ color, ink, symbol }, pad) => {
    const x = 9 + (pad % 2) * 25
    const y = 9 + Math.floor(pad / 2) * 25
    const isLit = pad === LIT
    return (
      <g key={pad}>
        {isLit && (
          <rect
            x={x - 2.5}
            y={y - 2.5}
            width="26"
            height="26"
            rx="7"
            fill={color}
            opacity="0.35"
          />
        )}
        <rect
          x={x}
          y={y}
          width="21"
          height="21"
          rx="5"
          fill={color}
          opacity={isLit ? 1 : 0.35}
        />
        <path
          d={symbol}
          transform={`translate(${x + 3.3} ${y + 3.3}) scale(0.6)`}
          fill={isLit ? ink : color}
        />
      </g>
    )
  }),
  load: () => import('./App.tsx'),
}
