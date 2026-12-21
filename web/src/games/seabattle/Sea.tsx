import type {
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
  Ref,
} from 'react'
import { useRef } from 'react'
import { COLUMN_NAMES } from './describe.ts'
import { hullPath, onGrid } from './hull.ts'
import { SIZE } from './types.ts'
import type { Cell, ShotResult } from './types.ts'

/** Squares are 10 units wide; the labels sit in the margin above and left. */
const MARGIN = 7
const VIEW = SIZE * 10 + MARGIN

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const clamp = (value: number) => Math.max(0, Math.min(value, SIZE - 1))

export type Source = 'mouse' | 'touch' | 'keyboard'

/** How a ship is drawn: afloat, sunk, shown at the end, or being placed. */
export type ShipLook = 'afloat' | 'sunk' | 'revealed' | 'ghost' | 'blocked'

export interface DrawnShip {
  key: string
  cells: readonly Cell[]
  look: ShipLook
}

export interface DrawnShot {
  cell: Cell
  result: ShotResult
}

export interface SeaCursor {
  cell: Cell
  /**
   * aim: a square to fire at. taken: one fired at before. anchor: where the
   * ship you place goes.
   */
  look: 'aim' | 'taken' | 'anchor'
}

const center = (cell: Cell) => ({ x: cell.col * 10 + 5, y: cell.row * 10 + 5 })

function Cross({ x, y, size }: { x: number; y: number; size: number }) {
  return (
    <path
      d={`M${x - size} ${y - size}l${size * 2} ${size * 2}m0 ${-size * 2}l${-size * 2} ${size * 2}`}
    />
  )
}

function ShotMark({ cell, result }: DrawnShot) {
  const { x, y } = center(cell)
  if (result === 'miss') {
    return (
      <g className="shot shot-miss">
        <circle cx={x} cy={y} r="1.9" />
      </g>
    )
  }
  return (
    <g className={`shot shot-${result}`}>
      {result === 'hit' && <circle cx={x} cy={y} r="3.4" />}
      <Cross x={x} y={y} size={result === 'hit' ? 1.55 : 2.1} />
    </g>
  )
}

interface SeaProps {
  side: 'own' | 'target'
  title: string
  /** The list of ships beside the title. */
  roster: ReactNode
  ships: readonly DrawnShip[]
  shots: readonly DrawnShot[]
  /** The latest shot, which gets a ring around it. */
  lastShot?: Cell
  cursor: SeaCursor | null
  /** Takes clicks and keys. */
  isActive: boolean
  /** The computer is about to fire. */
  isWaiting?: boolean
  label: string
  describedBy: string
  onPoint: (cell: Cell | null, source: Source) => void
  onPick: (cell: Cell, source: Source) => void
  onTurn?: () => void
  ref?: Ref<HTMLDivElement>
  /** Shown on top of the grid. */
  children?: ReactNode
}

export function Sea({
  side,
  title,
  roster,
  ships,
  shots,
  lastShot,
  cursor,
  isActive,
  isWaiting = false,
  label,
  describedBy,
  onPoint,
  onPick,
  onTurn,
  ref,
  children,
}: SeaProps) {
  const lastPointerType = useRef('mouse')

  function cellFromEvent(event: MouseEvent<HTMLElement>): Cell | null {
    const rect = event.currentTarget.getBoundingClientRect()
    const x = ((event.clientX - rect.left) / rect.width) * VIEW - MARGIN
    const y = ((event.clientY - rect.top) / rect.height) * VIEW - MARGIN
    const cell = { col: Math.floor(x / 10), row: Math.floor(y / 10) }
    const isOnGrid =
      cell.col >= 0 && cell.col < SIZE && cell.row >= 0 && cell.row < SIZE
    return isOnGrid ? cell : null
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (!isActive || event.pointerType === 'touch') return
    const cell = cellFromEvent(event)
    const isSame =
      cell !== null &&
      cell.col === cursor?.cell.col &&
      cell.row === cursor.cell.row
    if (!isSame) onPoint(cell, 'mouse')
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    if (!isActive) return
    const cell = cellFromEvent(event)
    if (cell === null) return
    onPick(cell, lastPointerType.current === 'touch' ? 'touch' : 'mouse')
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (!isActive) return
    const arrow = ARROWS[event.key]
    if (arrow) {
      const from = cursor?.cell
      onPoint(
        from
          ? {
              col: clamp(from.col + arrow.col),
              row: clamp(from.row + arrow.row),
            }
          : { col: 4, row: 4 },
        'keyboard',
      )
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor) onPick(cursor.cell, 'keyboard')
      else onPoint({ col: 4, row: 4 }, 'keyboard')
    } else if ((event.key === 'r' || event.key === 'R') && onTurn) {
      onTurn()
    } else {
      return
    }
    event.preventDefault()
  }

  const classes = ['board']
  if (isActive) classes.push('is-active')
  if (isWaiting) classes.push('is-waiting')
  if (cursor?.look === 'aim') classes.push('is-aiming')

  return (
    <section className={`sea sea-${side}`} aria-label={title}>
      <div className="sea-top">
        <h2 className="sea-title">{title}</h2>
        {roster}
      </div>
      <div className="board-frame">
        <div
          ref={ref}
          className={classes.join(' ')}
          role="application"
          aria-label={label}
          aria-describedby={describedBy}
          tabIndex={isActive ? 0 : -1}
          onPointerDown={(event) => {
            lastPointerType.current = event.pointerType
          }}
          onPointerMove={handlePointerMove}
          onPointerLeave={(event) => {
            if (event.pointerType !== 'touch' && isActive)
              onPoint(null, 'mouse')
          }}
          onClick={handleClick}
          onKeyDown={handleKeyDown}
        >
          <svg
            viewBox={`${-MARGIN} ${-MARGIN} ${VIEW} ${VIEW}`}
            aria-hidden="true"
          >
            {Array.from({ length: SIZE }, (_, index) => (
              <g key={index} className="label">
                <text x={index * 10 + 5} y={-MARGIN / 2}>
                  {COLUMN_NAMES[index]}
                </text>
                <text x={-MARGIN / 2} y={index * 10 + 5}>
                  {index + 1}
                </text>
              </g>
            ))}
            {Array.from({ length: SIZE * SIZE }, (_, index) => (
              <rect
                key={index}
                className="water"
                x={(index % SIZE) * 10 + 0.5}
                y={Math.floor(index / SIZE) * 10 + 0.5}
                width="9"
                height="9"
                rx="1.6"
              />
            ))}
            {ships.map(({ key, cells, look }) => (
              <g key={key} className={`ship ship-${look}`}>
                <path className="hull" d={hullPath(cells)} />
                {look !== 'blocked' &&
                  onGrid(cells).map((cell, index) => {
                    const { x, y } = center(cell)
                    return (
                      <circle
                        key={index}
                        className="turret"
                        cx={x}
                        cy={y}
                        r="1.25"
                      />
                    )
                  })}
              </g>
            ))}
            {shots.map((shot, index) => (
              <ShotMark key={index} {...shot} />
            ))}
            {lastShot && (
              <rect
                key={`${lastShot.col},${lastShot.row},${shots.length}`}
                className="last-shot"
                x={lastShot.col * 10 + 0.5}
                y={lastShot.row * 10 + 0.5}
                width="9"
                height="9"
                rx="1.6"
              />
            )}
            {cursor && (
              <g
                className={`cursor cursor-${cursor.look}`}
                transform={`translate(${cursor.cell.col * 10} ${cursor.cell.row * 10})`}
              >
                {cursor.look === 'aim' ? (
                  <>
                    <circle cx="5" cy="5" r="3.1" />
                    <path d="M5 0.8v2.4M5 6.8v2.4M0.8 5h2.4M6.8 5h2.4" />
                  </>
                ) : (
                  <rect x="0.5" y="0.5" width="9" height="9" rx="1.6" />
                )}
              </g>
            )}
          </svg>
        </div>
        {children}
      </div>
    </section>
  )
}
