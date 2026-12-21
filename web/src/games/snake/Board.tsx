import { memo, useId, useRef } from 'react'
import type { CSSProperties, PointerEvent, ReactNode, Ref } from 'react'
import { COLS, ROWS } from './types.ts'
import type { Cell, Direction, Snake } from './types.ts'

/** The head is drawn facing right, and turned to face the other ways. */
const HEAD_ROTATION: Record<Direction, number> = {
  right: 0,
  down: 90,
  left: 180,
  up: 270,
}

/** More parts than this can't fit on the board, so they aren't drawn. */
const MAX_PARTS = COLS * ROWS

/** How far a finger has to move on the board to steer, in pixels. */
const SWIPE_DISTANCE = 24

function place({ col, row }: Cell): CSSProperties {
  return { transform: `translate(${col * 100}%, ${row * 100}%)` }
}

/** The last two parts get smaller toward the tip of the tail. */
function partSize(index: number, length: number): number {
  const fromTail = length - 1 - index
  return fromTail >= 2 ? 1 : 0.84 + fromTail * 0.08
}

function swipeDirection(dx: number, dy: number): Direction | undefined {
  if (Math.max(Math.abs(dx), Math.abs(dy)) < SWIPE_DISTANCE) return undefined
  if (Math.abs(dx) > Math.abs(dy)) return dx > 0 ? 'right' : 'left'
  return dy > 0 ? 'down' : 'up'
}

interface HeadProps {
  direction: Direction
  isOver: boolean
}

function Head({ direction, isOver }: HeadProps) {
  return (
    <svg
      className="head-face"
      viewBox="0 0 24 24"
      style={{ rotate: `${HEAD_ROTATION[direction]}deg` }}
      aria-hidden="true"
    >
      <rect x="1" y="1" width="22" height="22" rx="9" />
      {isOver ? (
        <path
          className="eye-shut"
          d="M12.6 5.1l4.8 4.8m0-4.8l-4.8 4.8M12.6 14.1l4.8 4.8m0-4.8l-4.8 4.8"
        />
      ) : (
        <>
          <circle className="eye" cx="15" cy="7.5" r="3.3" />
          <circle className="eye" cx="15" cy="16.5" r="3.3" />
          <circle className="pupil" cx="16.3" cy="7.5" r="1.7" />
          <circle className="pupil" cx="16.3" cy="16.5" r="1.7" />
        </>
      )}
    </svg>
  )
}

function Apple() {
  return (
    <svg className="food-face" viewBox="0 0 24 24" aria-hidden="true">
      <path className="stem" d="M12 8.5c0-2 .5-3.6 1.8-5" />
      <path
        className="leaf"
        d="M13.4 5.6c.6-2.2 2.6-3.4 5.4-3.1-.6 2.3-2.6 3.5-5.4 3.1z"
      />
      <path
        className="apple"
        d="M12 8.2c1.6-1.3 4.2-1.6 6 0 2.4 2.2 1.7 7-.6 10-1.4 1.9-3.3 2.6-5.4 1.7-2.1.9-4 .2-5.4-1.7-2.3-3-3-7.8-.6-10 1.8-1.6 4.4-1.3 6 0z"
      />
      <ellipse className="shine" cx="8.6" cy="11.6" rx="1.4" ry="2.3" />
    </svg>
  )
}

interface BoardProps {
  snake: Snake
  food: Cell | undefined
  /** Where the head looks. */
  facing: Direction
  isOver: boolean
  /** Seconds between two moves, which is how long a part takes to glide. */
  moveSeconds: number
  /** Changes with every new game, so the new snake doesn't glide in. */
  round: number
  /** What is going on, in words, under the board. */
  readout: string
  onSteer: (direction: Direction) => void
  /** A tap or click on the board that wasn't a swipe. */
  onTap: () => void
  boardRef: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

/** Draws the game. It changes only when the snake moves, not every frame. */
export const Board = memo(function Board({
  snake,
  food,
  facing,
  isOver,
  moveSeconds,
  round,
  readout,
  onSteer,
  onTap,
  boardRef,
  children,
}: BoardProps) {
  const readoutId = useId()
  const swipe = useRef<{ x: number; y: number; id: number; moved: boolean }>(
    null,
  )
  const parts = snake.slice(0, MAX_PARTS)

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    swipe.current = {
      x: event.clientX,
      y: event.clientY,
      id: event.pointerId,
      moved: false,
    }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const start = swipe.current
    if (!start || start.id !== event.pointerId) return
    const direction = swipeDirection(
      event.clientX - start.x,
      event.clientY - start.y,
    )
    if (!direction) return
    onSteer(direction)
    // Measure the next swipe from here, so one long drag can turn twice.
    swipe.current = {
      ...start,
      x: event.clientX,
      y: event.clientY,
      moved: true,
    }
  }

  function handlePointerUp(event: PointerEvent<HTMLElement>) {
    const start = swipe.current
    swipe.current = null
    if (start?.id === event.pointerId && !start.moved) onTap()
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className="board"
          style={{ '--move': `${moveSeconds}s` } as CSSProperties}
          role="application"
          aria-label="Snake. Steer with the arrow keys or W A S D. Space or P pauses."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={() => {
            swipe.current = null
          }}
        >
          {food && (
            <div
              key={`${round}:${food.col}:${food.row}`}
              className="food"
              style={place(food)}
            >
              <Apple />
            </div>
          )}
          <div key={round} className="snake-parts">
            {parts
              .map((cell, index) => (
                <div
                  key={index}
                  className={
                    index === 0 ? 'part head' : `part body-${index % 2}`
                  }
                  style={place(cell)}
                >
                  {index === 0 ? (
                    <Head direction={facing} isOver={isOver} />
                  ) : (
                    <div
                      className="part-face"
                      style={{ scale: partSize(index, parts.length) }}
                    />
                  )}
                </div>
              ))
              .reverse()}
          </div>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
})
