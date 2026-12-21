import { useEffect, useId, useRef, useState } from 'react'
import type { PointerEvent, ReactNode } from 'react'
import { freshLayout, matchLayout, moveLayout } from './sprites.ts'
import { TileFace } from './TileFace.tsx'
import { SIZE } from './types.ts'
import type { Blocked, Board as BoardData, Direction, Turn } from './types.ts'

/** How far a finger or the mouse has to move on the board to slide, in pixels. */
const SWIPE_DISTANCE = 24

/** Which way the board nudges when an arrow can't move anything. */
const NUDGE: Record<Direction, string> = {
  left: '-1.5% 0',
  right: '1.5% 0',
  up: '0 -1.5%',
  down: '0 1.5%',
}

function swipeDirection(dx: number, dy: number): Direction | undefined {
  if (Math.max(Math.abs(dx), Math.abs(dy)) < SWIPE_DISTANCE) return undefined
  if (Math.abs(dx) > Math.abs(dy)) return dx > 0 ? 'right' : 'left'
  return dy > 0 ? 'down' : 'up'
}

/** The board in words, for screen readers. */
function describeRows(board: BoardData): string {
  return board
    .map(
      (row, index) =>
        `Row ${index + 1}: ${row.map((value) => (value > 0 ? value : 'empty')).join(', ')}.`,
    )
    .join(' ')
}

interface BoardProps {
  present: Turn
  /** The turn before, to tell a move from an undo. */
  previous: Turn | null
  blocked: Blocked | null
  /** What just happened, in words, under the board. */
  readout: string
  onMove: (direction: Direction) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  present,
  previous,
  blocked,
  readout,
  onMove,
  children,
}: BoardProps) {
  const readoutId = useId()
  const rowsId = useId()
  const boardRef = useRef<HTMLDivElement>(null)
  const swipe = useRef<{ x: number; y: number; id: number } | null>(null)

  // Each tile keeps its element from turn to turn, so that it can slide. A
  // move follows the tiles; anything else, such as an undo, just redraws them.
  const [shown, setShown] = useState(() => ({
    turn: present,
    layout: freshLayout(present.board),
  }))
  let { layout } = shown
  if (shown.turn !== present) {
    layout =
      previous === shown.turn && present.direction
        ? moveLayout(shown.layout, present.board, present.direction, present.added)
        : matchLayout(shown.layout, present.board)
    setShown({ turn: present, layout })
  }

  useEffect(() => {
    if (blocked?.turn !== present) return
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    boardRef.current?.animate(
      [{ translate: '0 0' }, { translate: NUDGE[blocked.direction] }, { translate: '0 0' }],
      { duration: 180, easing: 'ease-out' },
    )
  }, [blocked, present])

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'mouse' && event.button !== 0) return
    swipe.current = { x: event.clientX, y: event.clientY, id: event.pointerId }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const start = swipe.current
    if (!start || start.id !== event.pointerId) return
    const direction = swipeDirection(event.clientX - start.x, event.clientY - start.y)
    if (!direction) return
    // One swipe is one move, however far it goes.
    swipe.current = null
    onMove(direction)
  }

  const endSwipe = () => {
    swipe.current = null
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className="board"
          role="application"
          aria-label="Doubles. Slide the tiles with the arrow keys or W A S D. U takes back a move."
          aria-describedby={`${rowsId} ${readoutId}`}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={endSwipe}
          onPointerCancel={endSwipe}
        >
          <div className="squares" aria-hidden="true">
            {Array.from({ length: SIZE * SIZE }, (_, index) => (
              <span key={index} />
            ))}
          </div>
          {layout.sprites.map(({ key, value, row, col, kind }) => (
            <div
              key={key}
              className={`tile is-${kind}`}
              style={{ transform: `translate(${col * 100}%, ${row * 100}%)` }}
              aria-hidden="true"
            >
              <TileFace value={value} />
            </div>
          ))}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
      <p className="visually-hidden" id={rowsId}>
        {describeRows(present.board)}
      </p>
    </div>
  )
}
