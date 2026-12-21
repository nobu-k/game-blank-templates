import { useId, useRef, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
} from 'react'
import { isLit } from './game.ts'
import { cellsSwitchedBy, isOnBoard, sameCell } from './gameState.ts'
import type { Board as BoardData, Cell, Hint } from './types.ts'

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

interface Cursor {
  cell: Cell
  source: 'mouse' | 'keyboard'
}

function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** What pressing `cell` would do, such as "turns 3 lights off and 2 on". */
function describePress(board: BoardData, cell: Cell): string {
  const cells = cellsSwitchedBy(board, cell)
  const lit = cells.filter((each) => isLit(board, each)).length
  const dark = cells.length - lit
  if (lit === 0) return `turns ${count(dark, 'light')} on`
  if (dark === 0) return `turns ${count(lit, 'light')} off`
  return `turns ${count(lit, 'light')} off and ${dark} on`
}

function describeHint({ cells, isTopRow }: Hint): string {
  if (cells.length === 0) return 'The hint found nothing to press.'
  const lights =
    cells.length === 1 ? 'the marked light' : `the ${cells.length} marked lights`
  if (isTopRow) {
    return `Only the bottom row is lit. Press ${lights} in the top row, then ask for another hint.`
  }
  const order = cells.length === 1 ? '' : ', in any order,'
  return `Press ${lights}${order} to chase every light down to the bottom row.`
}

interface BoardProps {
  board: BoardData
  hint: Hint | null
  /** Whether every light is off, so the board takes no more presses. */
  isOver: boolean
  onPress: (cell: Cell) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({ board, hint, isOver, onPress, children }: BoardProps) {
  const readoutId = useId()
  const lastPointerType = useRef('mouse')
  const [cursor, setCursor] = useState<Cursor | null>(null)

  const size = board.length
  const middle = { col: Math.floor(size / 2), row: Math.floor(size / 2) }
  const clamp = ({ col, row }: Cell): Cell => ({
    col: Math.max(0, Math.min(col, size - 1)),
    row: Math.max(0, Math.min(row, size - 1)),
  })

  // A new game can be smaller, so keep the keyboard cursor on the board.
  const cell =
    cursor?.source === 'keyboard'
      ? clamp(cursor.cell)
      : cursor && isOnBoard(board, cursor.cell)
        ? cursor.cell
        : null
  const active = isOver ? null : cell
  const keyboardCell = cursor?.source === 'keyboard' ? active : null
  const targets = active ? cellsSwitchedBy(board, active) : []
  const marked = hint?.cells ?? []
  const isMarked = (here: Cell) => marked.some((each) => sameCell(each, here))

  let readout =
    'Switch every light off. A press switches a light and its neighbors.'
  if (isOver) {
    readout = 'Every light is off.'
  } else if (active) {
    const where = `Row ${active.row + 1}, column ${active.col + 1}`
    const state = isLit(board, active) ? 'on' : 'off'
    const mark = isMarked(active) ? ', marked by the hint' : ''
    readout = `${where}: ${state}${mark}. A press ${describePress(board, active)}.`
  } else if (hint) {
    readout = describeHint(hint)
  }

  function cellFromEvent(event: MouseEvent<HTMLElement>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    return {
      col: Math.floor(((event.clientX - rect.left) / rect.width) * size),
      row: Math.floor(((event.clientY - rect.top) / rect.height) * size),
    }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'touch') return
    const next = cellFromEvent(event)
    setCursor((current) =>
      current?.source === 'mouse' && sameCell(current.cell, next)
        ? current
        : { cell: next, source: 'mouse' },
    )
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    if (event.pointerType !== 'touch') setCursor(null)
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    const clicked = cellFromEvent(event)
    if (isOnBoard(board, clicked)) onPress(clicked)
    // Fingers can't hover, so a tap leaves no cursor behind.
    if (lastPointerType.current === 'touch') setCursor(null)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      const to = cell
        ? { col: cell.col + arrow.col, row: cell.row + arrow.row }
        : middle
      setCursor({ cell: clamp(to), source: 'keyboard' })
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cell) onPress(cell)
      else setCursor({ cell: middle, source: 'keyboard' })
    } else {
      return
    }
    event.preventDefault()
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          className="board"
          style={{ '--size': size } as CSSProperties}
          role="application"
          aria-label="Board of lights. Move with the arrow keys and press Enter to press a light."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={(event) => {
            lastPointerType.current = event.pointerType
          }}
          onPointerMove={handlePointerMove}
          onPointerLeave={handlePointerLeave}
          onClick={handleClick}
          onKeyDown={handleKeyDown}
          onBlur={() =>
            setCursor((current) =>
              current?.source === 'keyboard' ? null : current,
            )
          }
        >
          {board.map((lights, row) =>
            lights.map((_, col) => {
              const here = { col, row }
              const classes = ['light']
              if (isLit(board, here)) classes.push('is-lit')
              if (targets.some((each) => sameCell(each, here))) {
                classes.push('is-target')
              }
              if (keyboardCell && sameCell(keyboardCell, here)) {
                classes.push('is-cursor')
              }
              return (
                <div key={`${col},${row}`} className={classes.join(' ')}>
                  <div className="light-face">
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                      <circle className="bulb" cx="12" cy="12" r="5.5" />
                      {!isOver && isMarked(here) && (
                        <circle className="hint-mark" cx="12" cy="12" r="9.25" />
                      )}
                    </svg>
                  </div>
                </div>
              )
            }),
          )}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {readout}
      </p>
    </div>
  )
}
