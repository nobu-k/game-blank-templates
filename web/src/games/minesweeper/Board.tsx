import { useEffect, useId, useRef, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  MouseEvent,
  PointerEvent,
  ReactNode,
} from 'react'
import { countMinesAround, neighborsOf } from './game.ts'
import type { Board as BoardData, Cell, Phase } from './types.ts'

/** What a click or tap on a covered square does. */
export type Mode = 'dig' | 'flag'

type Source = 'mouse' | 'touch' | 'keyboard'

interface Cursor {
  cell: Cell
  source: Source
}

/** How long a finger has to stay down to plant a flag. */
const LONG_PRESS_MS = 400

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

const isAt = (cell: Cell, col: number, row: number) =>
  cell.col === col && cell.row === row

export function FlagShape({ isWrong = false }: { isWrong?: boolean }) {
  return (
    <svg className="shape flag" viewBox="0 0 24 24" aria-hidden="true">
      <path
        className="flag-pole"
        d="M10.25 3.5h2.25v14h-2.25zM6.5 17h10.25a1.25 1.25 0 0 1 1.25 1.25v1.75h-12.75v-1.75a1.25 1.25 0 0 1 1.25-1.25z"
      />
      <path className="flag-cloth" d="M12.5 3.5 20.5 8 12.5 12.5z" />
      {isWrong && <path className="cross" d="M5 5 19 19M19 5 5 19" />}
    </svg>
  )
}

function MineShape() {
  return (
    <svg className="shape mine" viewBox="0 0 24 24" aria-hidden="true">
      <path
        className="mine-spikes"
        d="M12 3.5v17M3.5 12h17M6 6l12 12M18 6 6 18"
      />
      <circle className="mine-body" cx="12" cy="12" r="5.75" />
      <circle className="mine-shine" cx="10" cy="10" r="1.6" />
    </svg>
  )
}

/** The class names and the content of the square at `cell`. */
function drawSquare(
  board: BoardData,
  cell: Cell,
  phase: Phase,
): { names: string[]; content: ReactNode } {
  const square = board[cell.row][cell.col]
  if (!square.isRevealed && !square.isFlagged) {
    return { names: ['square', 'is-covered'], content: null }
  }
  if (!square.isRevealed) {
    // After a loss, a flag without a mine under it gets crossed out.
    const isWrong = phase === 'lost' && !square.isMine
    return {
      names: ['square', 'is-covered', 'is-flagged'],
      content: <FlagShape isWrong={isWrong} />,
    }
  }
  if (square.isMine) {
    return {
      names: ['square', 'is-revealed', 'is-mine'],
      content: <MineShape />,
    }
  }
  const mines = countMinesAround(board, cell)
  return mines > 0
    ? { names: ['square', 'is-revealed', `n${mines}`], content: mines }
    : { names: ['square', 'is-revealed'], content: null }
}

function plural(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? '' : 's'}`
}

/** One line about the square under the cursor, or about the game. */
function describe(
  board: BoardData,
  phase: Phase,
  mode: Mode,
  cursor: Cursor | null,
): string {
  if (phase === 'won') return 'Board cleared! Every mine is flagged.'
  if (phase === 'lost') return 'Boom! That was a mine.'

  const square = cursor && board[cursor.cell.row]?.[cursor.cell.col]
  if (!cursor || !square) {
    if (mode === 'flag') return 'Flag mode: tap a square to flag it.'
    return phase === 'ready'
      ? 'Pick a square to start: it’s never a mine.'
      : 'Right-click or hold to flag a mine.'
  }

  const { cell, source } = cursor
  const where =
    source === 'keyboard' ? `Row ${cell.row + 1}, column ${cell.col + 1}: ` : ''
  const sentence = (text: string) =>
    where ? where + text : text[0].toUpperCase() + text.slice(1)

  if (square.isFlagged) {
    const how = {
      mouse: mode === 'flag' ? 'Click' : 'Right-click',
      touch: mode === 'flag' ? 'Tap' : 'Hold',
      keyboard: 'Press F',
    }[source]
    return sentence(`flagged. ${how} to take the flag away.`)
  }
  if (!square.isRevealed) {
    const how = {
      mouse:
        mode === 'flag' ? 'click to flag' : 'click to dig, right-click to flag',
      touch: mode === 'flag' ? 'tap to flag' : 'tap to dig, hold to flag',
      keyboard: 'Enter digs, F flags',
    }[source]
    return where ? `${where}covered. ${how}.` : sentence(`${how}.`)
  }

  const mines = countMinesAround(board, cell)
  if (mines === 0) return sentence('no mines around.')
  const neighbors = neighborsOf(cell, board.length).flatMap(
    ({ col, row }) => board[row]?.[col] ?? [],
  )
  const flags = neighbors.filter((each) => each.isFlagged).length
  const isDone = neighbors.every((each) => each.isRevealed || each.isFlagged)
  if (flags !== mines || isDone) {
    return sentence(`${plural(mines, 'mine')} around, ${flags} flagged.`)
  }
  const how = { mouse: 'click', touch: 'tap', keyboard: 'press Enter' }[source]
  return sentence(
    `${plural(mines, 'mine')}, ${plural(flags, 'flag')}: ${how} to reveal the rest.`,
  )
}

interface BoardProps {
  board: BoardData
  phase: Phase
  /** The mines that went off. */
  exploded: readonly Cell[]
  mode: Mode
  onReveal: (cell: Cell) => void
  onFlag: (cell: Cell) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  phase,
  exploded,
  mode,
  onReveal,
  onFlag,
  children,
}: BoardProps) {
  const size = board.length
  const isOver = phase === 'won' || phase === 'lost'
  const readoutId = useId()
  const lastPointerType = useRef('mouse')
  const press = useRef<{ timer: number; x: number; y: number } | null>(null)
  const wasLongPress = useRef(false)
  const [cursor, setCursor] = useState<Cursor | null>(null)

  useEffect(() => () => clearTimeout(press.current?.timer), [])

  const cell = cursor?.cell
  const cursorSquare = cell && board[cell.row]?.[cell.col]
  // Around a revealed number, light up the squares it is about.
  const near =
    !isOver && cell && cursorSquare?.isRevealed
      ? neighborsOf(cell, size).filter(({ col, row }) => {
          const square = board[row]?.[col]
          return square && !square.isRevealed && !square.isFlagged
        })
      : []

  function cellFromEvent(event: MouseEvent<HTMLElement>): Cell {
    const rect = event.currentTarget.getBoundingClientRect()
    const clamp = (value: number) => Math.max(0, Math.min(size - 1, value))
    return {
      col: clamp(Math.floor(((event.clientX - rect.left) / rect.width) * size)),
      row: clamp(Math.floor(((event.clientY - rect.top) / rect.height) * size)),
    }
  }

  function cancelPress() {
    clearTimeout(press.current?.timer)
    press.current = null
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    lastPointerType.current = event.pointerType
    wasLongPress.current = false
    cancelPress()
    if (event.pointerType !== 'touch' || isOver) return
    // A finger held still on a covered square plants a flag.
    const pressed = cellFromEvent(event)
    if (board[pressed.row][pressed.col].isRevealed) return
    const timer = window.setTimeout(() => {
      press.current = null
      wasLongPress.current = true
      onFlag(pressed)
      setCursor({ cell: pressed, source: 'touch' })
    }, LONG_PRESS_MS)
    press.current = { timer, x: event.clientX, y: event.clientY }
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    if (event.pointerType === 'touch') {
      const start = press.current
      if (
        start &&
        Math.hypot(event.clientX - start.x, event.clientY - start.y) > 10
      ) {
        cancelPress()
      }
      return
    }
    const next = cellFromEvent(event)
    setCursor((current) =>
      current?.source === 'mouse' && isAt(current.cell, next.col, next.row)
        ? current
        : { cell: next, source: 'mouse' },
    )
  }

  function handlePointerLeave(event: PointerEvent<HTMLElement>) {
    cancelPress()
    if (event.pointerType !== 'touch') setCursor(null)
  }

  function act(target: Cell, source: Source) {
    const square = board[target.row][target.col]
    if (mode === 'flag' && !square.isRevealed) onFlag(target)
    else onReveal(target)
    if (source === 'touch') setCursor({ cell: target, source })
  }

  function handleClick(event: MouseEvent<HTMLElement>) {
    if (wasLongPress.current) {
      wasLongPress.current = false
      return
    }
    const source = lastPointerType.current === 'touch' ? 'touch' : 'mouse'
    act(cellFromEvent(event), source)
  }

  function handleContextMenu(event: MouseEvent<HTMLElement>) {
    event.preventDefault()
    // A long press on a touch screen is handled by its own timer.
    if (lastPointerType.current !== 'touch') onFlag(cellFromEvent(event))
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    if (event.ctrlKey || event.metaKey || event.altKey) return
    const arrow = ARROWS[event.key]
    if (arrow) {
      const clamp = (value: number) => Math.max(0, Math.min(size - 1, value))
      const to = cell
        ? { col: clamp(cell.col + arrow.col), row: clamp(cell.row + arrow.row) }
        : { col: 0, row: 0 }
      setCursor({ cell: to, source: 'keyboard' })
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cell) onReveal(cell)
      setCursor({ cell: cell ?? { col: 0, row: 0 }, source: 'keyboard' })
    } else if (event.key === 'f' || event.key === 'F') {
      if (cell) onFlag(cell)
      setCursor({ cell: cell ?? { col: 0, row: 0 }, source: 'keyboard' })
    } else {
      return
    }
    event.preventDefault()
  }

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          className={isOver ? 'board is-over' : 'board'}
          style={{ '--size': size } as CSSProperties}
          role="application"
          aria-label="Minefield. Move with the arrow keys, press Enter to reveal a square and F to flag it."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={cancelPress}
          onPointerCancel={cancelPress}
          onPointerLeave={handlePointerLeave}
          onClick={handleClick}
          onContextMenu={handleContextMenu}
          onKeyDown={handleKeyDown}
        >
          {board.map((squares, row) =>
            squares.map((_, col) => {
              const { names, content } = drawSquare(board, { col, row }, phase)
              if (exploded.some((each) => isAt(each, col, row))) {
                names.push('is-exploded')
              }
              if (near.some((each) => isAt(each, col, row))) {
                names.push('is-near')
              }
              if (cell && isAt(cell, col, row)) {
                const isKey = cursor.source === 'keyboard'
                names.push(isKey ? 'is-focused' : 'is-pointed')
              }
              return (
                <div key={`${col},${row}`} className={names.join(' ')}>
                  {content}
                </div>
              )
            }),
          )}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {describe(board, phase, mode, cursor)}
      </p>
    </div>
  )
}
