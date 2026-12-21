import type { MouseEvent } from 'react'
import { capitalName, styleOf } from './look.ts'
import { COLORS } from './types.ts'

const colors = Array.from({ length: COLORS }, (_, color) => color)

/** Clicks and taps leave the focus where it is, such as on the board. */
const keepFocus = (event: MouseEvent) => event.preventDefault()

/** A square of a color with its mark, as on the board. */
export function Swatch({ color }: { color: number }) {
  const { name, symbol } = styleOf(color)
  return (
    <svg className={`swatch c-${name}`} viewBox="0 0 24 24" aria-hidden="true">
      <rect className="tile" width="24" height="24" rx="5" />
      <path className="mark" d={symbol} />
    </svg>
  )
}

interface PaletteProps {
  /** The region's color, which can't be picked. */
  current: number
  /** The color the Hint suggests, if any. */
  hint: number | null
  /** The color pointed at on the board, if any. */
  pointed: number | null
  isOver: boolean
  onPick: (color: number) => void
  onPoint: (color: number | null) => void
}

/** A button for every color. Keys 1 to 6 do the same. */
export function Palette({
  current,
  hint,
  pointed,
  isOver,
  onPick,
  onPoint,
}: PaletteProps) {
  return (
    <div className="palette" role="group" aria-label="Pick a color">
      {colors.map((color) => {
        const classes = ['pick']
        if (color === current) classes.push('is-current')
        if (color === hint) classes.push('is-hint')
        if (color === pointed) classes.push('is-pointed')
        const note =
          color === current ? ', your color' : color === hint ? ', the hint' : ''
        return (
          <button
            key={color}
            type="button"
            className={classes.join(' ')}
            aria-label={`${capitalName(color)}${note} (key ${color + 1})`}
            aria-keyshortcuts={String(color + 1)}
            disabled={isOver}
            onMouseDown={keepFocus}
            onClick={() => onPick(color)}
            onPointerEnter={(event) => {
              if (event.pointerType !== 'touch') onPoint(color)
            }}
            onPointerLeave={() => onPoint(null)}
            onFocus={() => onPoint(color)}
            onBlur={() => onPoint(null)}
          >
            <Swatch color={color} />
            <kbd aria-hidden="true">{color + 1}</kbd>
          </button>
        )
      })}
    </div>
  )
}
