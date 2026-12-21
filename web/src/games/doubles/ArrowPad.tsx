import type { Direction } from './types.ts'

const ARROWS: { direction: Direction; label: string; rotation: number }[] = [
  { direction: 'up', label: 'Slide up', rotation: 0 },
  { direction: 'left', label: 'Slide left', rotation: 270 },
  { direction: 'down', label: 'Slide down', rotation: 180 },
  { direction: 'right', label: 'Slide right', rotation: 90 },
]

interface ArrowPadProps {
  onMove: (direction: Direction) => void
  disabled: boolean
}

/** Arrow buttons, laid out like the arrow keys, for a mouse or a finger. */
export function ArrowPad({ onMove, disabled }: ArrowPadProps) {
  return (
    <div className="arrow-pad" role="group" aria-label="Slide the tiles">
      {ARROWS.map(({ direction, label, rotation }) => (
        <button
          key={direction}
          type="button"
          className={`arrow arrow-${direction}`}
          aria-label={label}
          disabled={disabled}
          onClick={() => onMove(direction)}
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
