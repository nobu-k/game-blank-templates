import { useEffect, useRef, useState } from 'react'

export type PadAction = 'left' | 'right' | 'rotate' | 'down' | 'drop'

/** How long a button has to be held before it repeats, and how often then. */
const FIRST_REPEAT_MS = 220
const REPEAT_MS = 70

const BUTTONS: {
  action: PadAction
  label: string
  repeats: boolean
  path: string
}[] = [
  {
    action: 'left',
    label: 'Left',
    repeats: true,
    path: 'M14.5 5.5 8 12l6.5 6.5',
  },
  {
    action: 'rotate',
    label: 'Rotate',
    repeats: false,
    path: 'M18.5 12a6.5 6.5 0 1 1-2-4.7M17 3.5v4.2h-4.2',
  },
  {
    action: 'right',
    label: 'Right',
    repeats: true,
    path: 'M9.5 5.5 16 12l-6.5 6.5',
  },
  {
    action: 'down',
    label: 'Down',
    repeats: true,
    path: 'M5.5 9.5 12 16l6.5-6.5',
  },
  {
    action: 'drop',
    label: 'Drop',
    repeats: false,
    path: 'M6 5.5l6 6 6-6M6 11.5l6 6 6-6M5 20.5h14',
  },
]

interface PadProps {
  onAction: (action: PadAction) => void
}

/**
 * Buttons for touch screens and the mouse. Holding Left, Right or Down
 * repeats, like holding a key.
 */
export function Pad({ onAction }: PadProps) {
  // Set by hand: acting on pointerdown keeps :active from showing.
  const [pressed, setPressed] = useState<PadAction | null>(null)
  const timer = useRef(0)
  const latest = useRef(onAction)
  useEffect(() => {
    latest.current = onAction
  })
  useEffect(() => () => clearTimeout(timer.current), [])

  function press(action: PadAction, repeats: boolean) {
    clearTimeout(timer.current)
    setPressed(action)
    latest.current(action)
    if (!repeats) return
    const repeat = (delay: number) => {
      timer.current = setTimeout(() => {
        latest.current(action)
        repeat(REPEAT_MS)
      }, delay)
    }
    repeat(FIRST_REPEAT_MS)
  }

  function release() {
    clearTimeout(timer.current)
    setPressed(null)
  }

  return (
    <div className="pad" role="group" aria-label="Move the piece">
      {BUTTONS.map(({ action, label, repeats, path }) => (
        <button
          key={action}
          type="button"
          className={
            action === pressed
              ? `pad-button pad-${action} is-pressed`
              : `pad-button pad-${action}`
          }
          aria-label={label}
          title={label}
          // Act as soon as the finger lands, and keep the focus where it is.
          onPointerDown={(event) => {
            if (event.button !== 0) return
            event.preventDefault()
            press(action, repeats)
          }}
          onPointerUp={release}
          onPointerLeave={release}
          onPointerCancel={release}
          onContextMenu={(event) => event.preventDefault()}
          onClick={(event) => {
            // Enter or Space on a focused button
            if (event.detail === 0) onAction(action)
          }}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={path} />
          </svg>
        </button>
      ))}
    </div>
  )
}
