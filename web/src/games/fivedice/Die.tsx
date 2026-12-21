import type { CSSProperties } from 'react'

/** Where the pips go on each face, in a 100 × 100 box. */
const PIPS: Readonly<Record<number, readonly (readonly [number, number])[]>> = {
  1: [[50, 50]],
  2: [
    [27, 27],
    [73, 73],
  ],
  3: [
    [27, 27],
    [50, 50],
    [73, 73],
  ],
  4: [
    [27, 27],
    [73, 27],
    [27, 73],
    [73, 73],
  ],
  5: [
    [27, 27],
    [73, 27],
    [50, 50],
    [27, 73],
    [73, 73],
  ],
  6: [
    [27, 25],
    [73, 25],
    [27, 50],
    [73, 50],
    [27, 75],
    [73, 75],
  ],
}

interface DieFaceProps {
  /** 1 to 6, or null for a die that hasn't been rolled yet. */
  face: number | null
  className?: string
  style?: CSSProperties
}

/**
 * A die with its pips. Anything but a whole number from 1 to 6 shows as
 * text, so that a mistake in a step is easy to spot.
 */
export function DieFace({ face, className, style }: DieFaceProps) {
  const pips = face === null ? [] : PIPS[face]
  return (
    <svg
      className={className ? `die-face ${className}` : 'die-face'}
      viewBox="0 0 100 100"
      aria-hidden="true"
      style={style}
    >
      <rect className="die-body" x="3" y="3" width="94" height="94" rx="19" />
      {pips ? (
        pips.map(([cx, cy]) => (
          <circle key={`${cx} ${cy}`} className="pip" cx={cx} cy={cy} r="9.5" />
        ))
      ) : (
        <text className="die-odd" x="50" y="50" dy="0.35em">
          {String(face)}
        </text>
      )}
    </svg>
  )
}
