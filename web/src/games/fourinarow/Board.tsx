import { useId, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  PointerEvent,
  ReactNode,
  Ref,
} from 'react'
import { lowestEmptyRow } from './game.ts'
import { cellNumber } from './gameState.ts'
import { COLS, ROWS } from './types.ts'
import type { Board as BoardData, Disc } from './types.ts'

const MIDDLE = Math.floor(COLS / 2)

const clamp = (col: number) => Math.max(0, Math.min(col, COLS - 1))

/**
 * Red discs are round and yellow ones square, so they differ in shape, not
 * only in color. `row` makes a new disc fall from above the board to there.
 */
export function DiscShape({
  disc,
  row,
  isGhost = false,
}: {
  disc: Disc
  row?: number
  isGhost?: boolean
}) {
  const classes = ['disc', `disc-${disc}`]
  if (isGhost) classes.push('ghost')
  const style =
    row === undefined ? undefined : ({ '--row': row } as CSSProperties)
  return (
    <svg
      className={classes.join(' ')}
      style={style}
      viewBox="0 0 24 24"
      aria-hidden="true"
    >
      {disc === 'red' ? (
        <>
          <circle className="disc-body" cx="12" cy="12" r="10" />
          <circle className="disc-mark" cx="12" cy="12" r="5" />
        </>
      ) : (
        <>
          <rect
            className="disc-body"
            x="2.75"
            y="2.75"
            width="18.5"
            height="18.5"
            rx="4.5"
          />
          <rect
            className="disc-mark"
            x="7.5"
            y="7.5"
            width="9"
            height="9"
            rx="1.5"
          />
        </>
      )}
    </svg>
  )
}

interface BoardProps {
  board: BoardData
  /** The cells that are part of four in a row, by `cellNumber`. */
  lit: ReadonlySet<number>
  /** The disc a click drops now, or null while clicks do nothing. */
  next: Disc | null
  /** Someone has won, so the discs outside the line fade. */
  hasWinner: boolean
  /** The computer is about to move. */
  isWaiting: boolean
  /** What is going on, for the line under the board. */
  status: string
  onDrop: (col: number) => void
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
  onDrop,
  ref,
  children,
}: BoardProps) {
  const readoutId = useId()
  // The column picked with the keyboard, or null while the mouse or a
  // finger is used.
  const [cursor, setCursor] = useState<number | null>(null)
  const landings = Array.from({ length: COLS }, (_, col) =>
    lowestEmptyRow(board, col),
  )

  function drop(col: number) {
    if (next !== null) onDrop(col)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const { key } = event
    if (key === 'ArrowLeft' || key === 'ArrowRight') {
      const step = key === 'ArrowLeft' ? -1 : 1
      setCursor(cursor === null ? MIDDLE : clamp(cursor + step))
    } else if (key === 'Home' || key === 'End') {
      setCursor(key === 'Home' ? 0 : COLS - 1)
    } else if (key === 'Enter' || key === ' ') {
      if (cursor === null) setCursor(MIDDLE)
      else drop(cursor)
    } else if (/^[1-7]$/.test(key)) {
      const col = Number(key) - 1
      setCursor(col)
      drop(col)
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

  const focused =
    cursor === null || next === null
      ? ''
      : `Column ${cursor + 1}${landings[cursor] === -1 ? ' is full' : ''}. `

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label="Game board. Pick a column with the arrow keys and drop with Enter, or press 1 to 7."
          aria-describedby={readoutId}
          tabIndex={0}
          onKeyDown={handleKeyDown}
          onPointerMove={handlePointerMove}
          onBlur={() => setCursor(null)}
        >
          {landings.map((landing, col) => {
            const columnClasses = ['column']
            if (landing === -1) columnClasses.push('is-full')
            if (col === cursor) columnClasses.push('is-focused')
            return (
              <div
                key={col}
                className={columnClasses.join(' ')}
                onClick={() => drop(col)}
              >
                {Array.from({ length: ROWS }, (_, row) => {
                  const disc = board[row]?.[col] ?? null
                  const isLanding = row === landing && disc === null
                  const spaceClasses = ['space']
                  if (disc !== null) spaceClasses.push(`space-${disc}`)
                  if (lit.has(cellNumber({ col, row }))) {
                    spaceClasses.push('is-lit')
                  }
                  return (
                    <div key={row} className={spaceClasses.join(' ')}>
                      {disc !== null ? (
                        <DiscShape key={disc} disc={disc} row={row} />
                      ) : (
                        isLanding &&
                        next !== null && (
                          <DiscShape key="ghost" disc={next} isGhost />
                        )
                      )}
                      {isLanding && (
                        <span className="column-number" aria-hidden="true">
                          {col + 1}
                        </span>
                      )}
                    </div>
                  )
                })}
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
