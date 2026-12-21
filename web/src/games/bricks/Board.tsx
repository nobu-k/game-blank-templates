import { memo, useId, useRef } from 'react'
import type { PointerEvent, ReactNode, Ref } from 'react'
import { LAUNCH_ANGLE, paddleRect } from './gameState.ts'
import { BALL_RADIUS, HEIGHT, WIDTH } from './types.ts'
import type { Ball, Brick } from './types.ts'

/** Each row has its own color and mark, so color is never the only cue. */
const ROW_STYLES = [
  { name: 'red', mark: 'M12 5.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 0 0 0-13z' },
  { name: 'yellow', mark: 'M12 4 20 12 12 20 4 12z' },
  { name: 'blue', mark: 'M6 6h12v12H6z' },
  { name: 'green', mark: 'M12 5 20 18.5H4z' },
  { name: 'purple', mark: 'M9.5 4.5h5v5h5v5h-5v5h-5v-5h-5v-5h5z' },
]

/** How far a finger can move on the board and still count as a tap, in pixels. */
const TAP_DISTANCE = 10

function rowStyle(row: number) {
  const count = ROW_STYLES.length
  return ROW_STYLES[((row % count) + count) % count] ?? ROW_STYLES[0]
}

interface BrickShapeProps {
  brick: Brick
  className?: string
}

function BrickShape({ brick, className }: BrickShapeProps) {
  const { x, y, width, height, row } = brick
  const style = rowStyle(row)
  const size = Math.min(height * 0.72, width * 0.5)
  return (
    <g className={`brick brick-${style.name}${className ? ` ${className}` : ''}`}>
      <rect className="brick-face" x={x} y={y} width={width} height={height} rx="3.5" />
      <rect
        className="brick-shine"
        x={x + 3}
        y={y + 2}
        width={Math.max(width - 6, 0)}
        height="2.5"
        rx="1.25"
      />
      <path
        className="brick-mark"
        d={style.mark}
        transform={`translate(${x + (width - size) / 2} ${y + (height - size) / 2}) scale(${size / 24})`}
      />
    </g>
  )
}

/** The bricks still standing. They change only when one breaks. */
const Wall = memo(function Wall({ bricks }: { bricks: readonly Brick[] }) {
  return (
    <g>
      {bricks.map((brick) => (
        <BrickShape key={`${brick.x},${brick.y}`} brick={brick} />
      ))}
    </g>
  )
})

interface BurstsProps {
  broken: readonly Brick[]
  /** How many bricks this game has broken, so each burst keeps its key. */
  hits: number
}

/** The last bricks broken, each bursting once. */
const Bursts = memo(function Bursts({ broken, hits }: BurstsProps) {
  return (
    <g aria-hidden="true">
      {broken.map((brick, index) => (
        <BrickShape
          key={hits - broken.length + index}
          brick={brick}
          className="is-broken"
        />
      ))}
    </g>
  )
})

interface BoardProps {
  ball: Ball
  /** Where the middle of the paddle is. */
  paddle: number
  bricks: readonly Brick[]
  broken: readonly Brick[]
  hits: number
  /** Which way a waiting ball will be launched, or undefined if none waits. */
  launchSide: 1 | -1 | undefined
  /** Whether the game is over, with the last ball gone. */
  isOver: boolean
  /** What is going on, in words, under the board. */
  readout: string
  /** The player points at `x`, in units across the field. */
  onAim: (x: number) => void
  /** A click, or a tap that wasn't a drag. */
  onTap: () => void
  boardRef: Ref<HTMLDivElement>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  ball,
  paddle,
  bricks,
  broken,
  hits,
  launchSide,
  isOver,
  readout,
  onAim,
  onTap,
  boardRef,
  children,
}: BoardProps) {
  const readoutId = useId()
  const press = useRef<{ id: number; x: number; y: number; moved: boolean }>(
    null,
  )
  const paddleBox = paddleRect(paddle)

  function fieldX(event: PointerEvent<HTMLElement>): number {
    const rect = event.currentTarget.getBoundingClientRect()
    return ((event.clientX - rect.left) / rect.width) * WIDTH
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    press.current = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      moved: false,
    }
    if (event.pointerType !== 'mouse') {
      // Keep following the finger when it slides off the board.
      event.currentTarget.setPointerCapture(event.pointerId)
      onAim(fieldX(event))
    }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const start = press.current
    if (event.pointerType !== 'mouse' && start?.id !== event.pointerId) return
    if (
      start?.id === event.pointerId &&
      Math.hypot(event.clientX - start.x, event.clientY - start.y) >
        TAP_DISTANCE
    ) {
      start.moved = true
    }
    onAim(fieldX(event))
  }

  function handlePointerUp(event: PointerEvent<HTMLElement>) {
    const start = press.current
    press.current = null
    if (start?.id !== event.pointerId) return
    if (event.pointerType === 'mouse' || !start.moved) onTap()
  }

  // A short dotted line shows where a waiting ball will go.
  const aimX = launchSide === undefined ? 0 : launchSide * Math.sin(LAUNCH_ANGLE)
  const aimY = -Math.cos(LAUNCH_ANGLE)

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={launchSide === undefined ? 'board' : 'board is-serving'}
          role="application"
          aria-label="Bricks. Move the paddle with the mouse, a finger, or the left and right arrow keys. Space launches the ball, and pauses."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={() => {
            press.current = null
          }}
        >
          <svg
            className="field"
            viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
            aria-hidden="true"
          >
            <Wall bricks={bricks} />
            <Bursts broken={broken} hits={hits} />
            {launchSide !== undefined && (
              <line
                className="aim"
                x1={ball.x + aimX * (BALL_RADIUS + 8)}
                y1={ball.y + aimY * (BALL_RADIUS + 8)}
                x2={ball.x + aimX * (BALL_RADIUS + 40)}
                y2={ball.y + aimY * (BALL_RADIUS + 40)}
              />
            )}
            <rect
              className="paddle"
              x={paddleBox.x}
              y={paddleBox.y}
              width={paddleBox.width}
              height={paddleBox.height}
              rx={paddleBox.height / 2}
            />
            <rect
              className="paddle-shine"
              x={paddleBox.x + 6}
              y={paddleBox.y + 2}
              width={paddleBox.width - 12}
              height="2"
              rx="1"
            />
            {!isOver && (
              <circle className="ball" cx={ball.x} cy={ball.y} r={BALL_RADIUS} />
            )}
          </svg>
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
