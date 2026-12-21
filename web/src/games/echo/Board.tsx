import { memo, useId } from 'react'
import type { CSSProperties, ReactNode, Ref } from 'react'
import { PADS } from './pads.ts'
import type { Pad } from './types.ts'

interface BoardProps {
  /** The pad that is lit now. */
  lit: Pad | null
  /** Whether the game is showing the sequence, so presses don't count. */
  isWatching: boolean
  /** After a game: the pad pressed by mistake, and the one that was due. */
  wrong: Pad | null
  expected: Pad | null
  /** What is going on, in words, under the board. */
  readout: string
  onPress: (pad: Pad) => void
  /** The pads' group, which takes the focus after a button, so Space pauses. */
  padsRef: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

/** The four pads in a 2 × 2 grid. */
export const Board = memo(function Board({
  lit,
  isWatching,
  wrong,
  expected,
  readout,
  onPress,
  padsRef,
  children,
}: BoardProps) {
  const readoutId = useId()

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={padsRef}
          className={isWatching ? 'pads is-watching' : 'pads'}
          tabIndex={-1}
          role="group"
          aria-label="Pads. Press them with keys 1 to 4 or the arrow keys."
          aria-describedby={readoutId}
        >
          {PADS.map((look, pad) => {
            const classes = ['pad']
            if (pad === lit) classes.push('is-lit')
            if (pad === wrong) classes.push('is-wrong')
            if (pad === expected) classes.push('is-expected')
            return (
              <button
                key={look.name}
                type="button"
                className={classes.join(' ')}
                style={
                  { '--color': look.color, '--ink': look.ink } as CSSProperties
                }
                aria-label={`${capitalize(look.name)}, key ${pad + 1}`}
                // Pressing down is quicker than a whole click.
                onPointerDown={(event) => {
                  if (event.button === 0) onPress(pad)
                }}
                // Enter or Space on a pad that has the focus.
                onClick={(event) => {
                  if (event.detail === 0) onPress(pad)
                }}
                // A click leaves the focus where it was, so Space still pauses.
                onMouseDown={(event) => event.preventDefault()}
                onContextMenu={(event) => event.preventDefault()}
              >
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d={look.symbol} />
                </svg>
                <span className="pad-keys" aria-hidden="true">
                  {pad + 1} {look.arrow}
                </span>
              </button>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
})
