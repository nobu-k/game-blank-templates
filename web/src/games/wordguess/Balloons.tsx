import type { CSSProperties } from 'react'
import type { Status } from './types.ts'

/** Where the strings meet. */
const KNOT = { x: 100, y: 176 }
/** Half the width and half the height of a balloon. */
const RX = 20
const RY = 24

/**
 * Where each balloon floats, its color, and after how many wrong letters it
 * pops. The back row comes first, so the front row is drawn over it.
 */
const BALLOONS = [
  { x: 64, y: 52, color: 'red', popsAt: 5 },
  { x: 100, y: 40, color: 'yellow', popsAt: 7 },
  { x: 136, y: 52, color: 'blue', popsAt: 3 },
  { x: 44, y: 94, color: 'purple', popsAt: 1 },
  { x: 82, y: 90, color: 'green', popsAt: 6 },
  { x: 118, y: 90, color: 'red', popsAt: 4 },
  { x: 156, y: 94, color: 'yellow', popsAt: 2 },
] as const

/** A balloon around (x, y): round on top, a little narrower at the bottom. */
const body = (x: number, y: number) =>
  `M${x} ${y - RY}C${x + RX * 1.6} ${y - RY} ${x + RX * 1.05} ${y + RY * 0.75} ${x} ${y + RY}` +
  `C${x - RX * 1.05} ${y + RY * 0.75} ${x - RX * 1.6} ${y - RY} ${x} ${y - RY}Z`

const string = (x: number, y: number) => {
  const top = y + RY + 4
  return `M${x} ${top}Q${x + (KNOT.x - x) * 0.15} ${(top + KNOT.y) / 2 + 8} ${KNOT.x} ${KNOT.y}`
}

/** Short lines that fly out when a balloon pops. */
const sparks = Array.from({ length: 8 }, (_, index) => {
  const angle = (index * Math.PI) / 4 + Math.PI / 8
  return { dx: Math.cos(angle), dy: Math.sin(angle) }
})

interface BalloonsProps {
  /** Balloons still there, from 0 to CHANCES. */
  left: number
  status: Status
}

/** A bunch of balloons. One pops for every wrong letter. */
export function Balloons({ left, status }: BalloonsProps) {
  const misses = BALLOONS.length - left

  return (
    <svg
      className={`balloons is-${status}`}
      viewBox="16 4 168 216"
      role="img"
      aria-label={`${left} of ${BALLOONS.length} balloons left`}
    >
      <g className="bunch">
        {BALLOONS.map(({ x, y, popsAt }) => (
          <path
            key={`${x} ${y}`}
            className={misses >= popsAt ? 'string is-popped' : 'string'}
            d={string(x, y)}
          />
        ))}
        <path className="ribbon" d="M100 176q-9 16-4 38M100 176q8 14 7 34" />
        <path
          className="bow"
          d="M100 176c-6-9-17-8-15 0s9 4 15 0c6-9 17-8 15 0s-9 4-15 0Z"
        />
        {BALLOONS.map(({ x, y, color, popsAt }) => {
          const isPopped = misses >= popsAt
          return (
            <g
              key={`${x} ${y}`}
              className={isPopped ? 'balloon is-popped' : 'balloon'}
              style={
                {
                  '--fill': `var(--${color})`,
                  '--x': `${x}px`,
                  '--y': `${y}px`,
                } as CSSProperties
              }
            >
              <g className="balloon-shape">
                <path className="balloon-body" d={body(x, y)} />
                <path
                  className="balloon-body"
                  d={`M${x - 4} ${y + RY + 5}L${x} ${y + RY - 1}L${x + 4} ${y + RY + 5}Z`}
                />
                <ellipse
                  className="balloon-shine"
                  cx={x - 8}
                  cy={y - 9}
                  rx="4"
                  ry="7.5"
                  transform={`rotate(25 ${x - 8} ${y - 9})`}
                />
              </g>
              {isPopped && (
                <g className="sparks">
                  {sparks.map(({ dx, dy }, index) => (
                    <line
                      key={index}
                      x1={x + dx * 16}
                      y1={y + dy * 16}
                      x2={x + dx * 27}
                      y2={y + dy * 27}
                    />
                  ))}
                </g>
              )}
            </g>
          )
        })}
      </g>
    </svg>
  )
}
