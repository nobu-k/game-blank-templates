import { useState } from 'react'
import type { Direction } from './types.ts'

const ARROWS: { direction: Direction; label: string; rotation: number }[] = [
  { direction: 'up', label: 'Up', rotation: 0 },
  { direction: 'left', label: 'Left', rotation: 270 },
  { direction: 'right', label: 'Right', rotation: 90 },
  { direction: 'down', label: 'Down', rotation: 180 },
]

interface ArrowPadProps {
  onSteer: (direction: Direction) => void
}

/** Arrow buttons for touch screens, where there are no arrow keys. */
export function ArrowPad({ onSteer }: ArrowPadProps) {
  // Set by hand: steering on pointerdown keeps :active from showing.
  const [pressed, setPressed] = useState<Direction | null>(null)
  const release = () => setPressed(null)

  return (
    <div className="arrow-pad" role="group" aria-label="Steer">
      {ARROWS.map(({ direction, label, rotation }) => (
        <button
          key={direction}
          type="button"
          className={
            direction === pressed
              ? `arrow arrow-${direction} is-pressed`
              : `arrow arrow-${direction}`
          }
          aria-label={label}
          // Steer as soon as the finger lands, and keep the focus where it is.
          onPointerDown={(event) => {
            event.preventDefault()
            setPressed(direction)
            onSteer(direction)
          }}
          onPointerUp={release}
          onPointerLeave={release}
          onPointerCancel={release}
          onClick={(event) => {
            if (event.detail === 0) onSteer(direction)
          }}
        >
          <svg
            viewBox="0 0 24 24"
            style={{ rotate: `${rotation}deg` }}
            aria-hidden="true"
          >
            <path d="M5.5 15.5 12 9l6.5 6.5" />
          </svg>
        </button>
      ))}
    </div>
  )
}
