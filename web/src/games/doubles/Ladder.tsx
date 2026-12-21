import { TileFace } from './TileFace.tsx'
import { TARGET } from './types.ts'

/** 2, 4, 8 and so on up to the target. */
const RUNGS = Array.from({ length: Math.log2(TARGET) }, (_, index) => 2 ** (index + 1))

interface LadderProps {
  /** The highest tile on the board. */
  highest: number
}

/** The way from 2 to the target, lit up as far as the highest tile. */
export function Ladder({ highest }: LadderProps) {
  const rungs = highest > TARGET ? [...RUNGS, highest] : RUNGS
  return (
    <div className="ladder-area">
      <ol className="ladder" aria-hidden="true">
        {rungs.map((value) => {
          const classes = [value <= highest ? 'is-made' : 'is-ahead']
          if (value === TARGET) classes.push('is-target')
          if (value === highest) classes.push('is-highest')
          return (
            <li key={value} className={classes.join(' ')}>
              <TileFace value={value} />
            </li>
          )
        })}
      </ol>
      <p className="visually-hidden">
        {highest > 0 ? `Highest tile: ${highest}.` : 'No tiles yet.'} Target:{' '}
        {TARGET}.
      </p>
    </div>
  )
}
