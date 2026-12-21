import { hullPath } from './hull.ts'
import { isSunk } from './game.ts'
import { shipWithLength } from './describe.ts'
import { FLEET } from './types.ts'
import type { Cell, Fleet } from './types.ts'

/** placed, next or waiting while you place your fleet; afloat or sunk after. */
type Status = 'placed' | 'next' | 'waiting' | 'afloat' | 'sunk'

const STATUS_WORDS: Record<Status, string> = {
  placed: 'placed',
  next: 'to place now',
  waiting: 'still to place',
  afloat: 'afloat',
  sunk: 'sunk',
}

interface RosterProps {
  label: string
  fleet: Fleet
  shots: readonly Cell[]
  /** Whether you're placing this fleet now. */
  isPlacing: boolean
}

/** The ships of a fleet in a row, each drawn as long as it is. */
export function Roster({ label, fleet, shots, isPlacing }: RosterProps) {
  function statusOf(index: number): Status {
    const ship = fleet[index]
    if (isPlacing) {
      if (ship) return 'placed'
      return index === fleet.length ? 'next' : 'waiting'
    }
    return ship && isSunk(ship, shots) ? 'sunk' : 'afloat'
  }

  return (
    <ul className="roster" aria-label={label}>
      {FLEET.map((length, index) => {
        const status = statusOf(index)
        const cells = Array.from({ length }, (_, col) => ({ col, row: 0 }))
        return (
          <li key={index} className={`roster-ship is-${status}`}>
            <svg viewBox={`0 0 ${length * 10} 10`} aria-hidden="true">
              <path d={hullPath(cells)} />
              {status === 'sunk' && (
                <path className="strike" d={`M3 8.5 ${length * 10 - 3} 1.5`} />
              )}
            </svg>
            <span className="visually-hidden">
              {shipWithLength(index)}: {STATUS_WORDS[status]}
            </span>
          </li>
        )
      })}
    </ul>
  )
}
