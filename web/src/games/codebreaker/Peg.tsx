import { styleOf } from './pegs.ts'

/** A round peg with its color's symbol on it. */
export function Peg({ color }: { color: number }) {
  const { name, symbol } = styleOf(color)
  return (
    <svg className={`peg peg-${name}`} viewBox="0 0 24 24" aria-hidden="true">
      <circle className="peg-body" cx="12" cy="12" r="12" />
      <path d={symbol} />
    </svg>
  )
}
