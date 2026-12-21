import type { MouseEvent } from 'react'
import { Peg } from './Peg.tsx'
import { colorName } from './pegs.ts'
import { COLORS } from './types.ts'

const colors = Array.from({ length: COLORS }, (_, color) => color)

/** Clicks and taps leave the focus where it is, so Enter still checks the guess. */
const keepFocus = (event: MouseEvent) => event.preventDefault()

interface PaletteProps {
  isPlaying: boolean
  canRemove: boolean
  canCheck: boolean
  onAdd: (color: number) => void
  onRemove: () => void
  onCheck: () => void
}

/** The buttons to make a guess with. Keys 1 to 6, Backspace and Enter do the same. */
export function Palette({
  isPlaying,
  canRemove,
  canCheck,
  onAdd,
  onRemove,
  onCheck,
}: PaletteProps) {
  return (
    <div className="palette" role="group" aria-label="Make a guess">
      {colors.map((color) => (
        <button
          key={color}
          type="button"
          className="pick"
          aria-label={`${colorName(color)} (key ${color + 1})`}
          aria-keyshortcuts={String(color + 1)}
          disabled={!isPlaying}
          onMouseDown={keepFocus}
          onClick={() => onAdd(color)}
        >
          <Peg color={color} />
          <kbd aria-hidden="true">{color + 1}</kbd>
        </button>
      ))}
      <button
        type="button"
        className="back"
        aria-label="Take back the last peg (Backspace)"
        aria-keyshortcuts="Backspace"
        disabled={!isPlaying || !canRemove}
        onMouseDown={keepFocus}
        onClick={onRemove}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M9 5.5h10a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1-1.5 1.5H9L3.5 12z" />
          <path d="m11.5 9.5 5 5m0-5-5 5" />
        </svg>
      </button>
      <button
        type="button"
        className="primary check"
        aria-keyshortcuts="Enter"
        disabled={!isPlaying || !canCheck}
        onMouseDown={keepFocus}
        onClick={onCheck}
      >
        Check
      </button>
    </div>
  )
}
