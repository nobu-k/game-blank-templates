import { useId, useState } from 'react'
import type { KeyboardEvent, PointerEvent, ReactNode, Ref } from 'react'
import { squareName } from './describe.ts'
import type { Board as BoardData, Mark } from './types.ts'

const ARROWS: Record<string, { col: number; row: number }> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const clamp = (value: number) => Math.max(0, Math.min(value, 2))

/** X is a cross and O a ring, so the marks differ in shape, not only color. */
export function MarkShape({
  mark,
  isGhost = false,
}: {
  mark: Mark
  isGhost?: boolean
}) {
  const classes = ['mark', `mark-${mark.toLowerCase()}`]
  if (isGhost) classes.push('ghost')
  return (
    <svg className={classes.join(' ')} viewBox="0 0 24 24" aria-hidden="true">
      {mark === 'X' ? (
        <>
          <path d="M6 6 18 18" pathLength={1} />
          <path d="M18 6 6 18" pathLength={1} />
        </>
      ) : (
        <circle cx="12" cy="12" r="6.75" pathLength={1} />
      )}
    </svg>
  )
}

interface BoardProps {
  board: BoardData
  /** The squares that are part of three in a row. */
  lit: ReadonlySet<number>
  /** The mark a click places now, or null while clicks do nothing. */
  next: Mark | null
  /** Someone has won, so the marks outside the line fade. */
  hasWinner: boolean
  /** The computer is about to move. */
  isWaiting: boolean
  /** What is going on, for the line under the board. */
  status: string
  onPlace: (square: number) => void
  ref?: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  lit,
  next,
  hasWinner,
  isWaiting,
  status,
  onPlace,
  ref,
  children,
}: BoardProps) {
  const readoutId = useId()
  // The square picked with the keyboard, or null while the mouse or a
  // finger is used.
  const [cursor, setCursor] = useState<number | null>(null)

  function place(square: number) {
    if (next !== null) onPlace(square)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      if (cursor === null) {
        setCursor(4)
      } else {
        const col = clamp((cursor % 3) + arrow.col)
        const row = clamp(Math.floor(cursor / 3) + arrow.row)
        setCursor(row * 3 + col)
      }
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor === null) setCursor(4)
      else place(cursor)
    } else if (/^[1-9]$/.test(event.key)) {
      const square = Number(event.key) - 1
      setCursor(square)
      place(square)
    } else {
      return
    }
    event.preventDefault()
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'mouse' && cursor !== null) setCursor(null)
  }

  const classes = ['board']
  if (next !== null) classes.push('is-playable')
  if (isWaiting) classes.push('is-waiting')
  if (hasWinner) classes.push('has-winner')
  if (cursor !== null) classes.push('is-keyboard')

  const name = cursor === null ? '' : squareName(cursor)
  const focused =
    cursor === null || next === null
      ? ''
      : `${name[0].toUpperCase()}${name.slice(1)}: ${board[cursor] ?? 'free'}. `

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label="Game board. Pick a square with the arrow keys and Enter, or press 1 to 9."
          aria-describedby={readoutId}
          tabIndex={0}
          onKeyDown={handleKeyDown}
          onPointerMove={handlePointerMove}
          onBlur={() => setCursor(null)}
        >
          {board.map((mark, square) => {
            const squareClasses = [
              'square',
              mark === null ? 'is-empty' : `square-${mark.toLowerCase()}`,
            ]
            if (lit.has(square)) squareClasses.push('is-lit')
            if (square === cursor) squareClasses.push('is-focused')
            return (
              <div
                key={square}
                className={squareClasses.join(' ')}
                onClick={() => place(square)}
              >
                {mark !== null ? (
                  <MarkShape key="mark" mark={mark} />
                ) : (
                  next !== null && <MarkShape key="ghost" mark={next} isGhost />
                )}
                {mark === null && (
                  <span className="square-number" aria-hidden="true">
                    {square + 1}
                  </span>
                )}
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {focused}
        {status}
      </p>
    </div>
  )
}
