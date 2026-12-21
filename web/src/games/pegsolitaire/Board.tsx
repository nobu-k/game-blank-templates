import { useId, useRef, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  PointerEvent,
  ReactNode,
} from 'react'
import { canJump, isOnBoard, jumpsFrom, middleOf, pegAt } from './game.ts'
import { GRID, sameCell } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { CENTER, SIZE } from './types.ts'
import type { Board as BoardData, Cell } from './types.ts'

const ARROWS: Record<string, Cell> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

/** How far a peg has to move under the pointer before it counts as dragged. */
const DRAG_START = 6

interface Pointer {
  cell: Cell
  source: 'mouse' | 'keyboard'
}

/** A finger or mouse button that is down on the board. */
interface Press {
  id: number
  cell: Cell
  x: number
  y: number
  /** Whether it went down on a peg, which it can then drag. */
  onPeg: boolean
  isDragging: boolean
}

interface Drag {
  from: Cell
  dx: number
  dy: number
  /** The cell under the pointer. */
  over: Cell | null
}

/** What changed from one board to the next, so it can be animated. */
interface Change {
  /** A peg that moved: forward by a jump, or back by undo. */
  moved: { from: Cell; to: Cell } | null
  /** The peg a jump took off. */
  taken: Cell | null
  /** Pegs that came back by undo or restart, other than one that moved. */
  returned: Cell[]
}

interface Motion {
  board: BoardData
  change: Change | null
  /** Counts the changes, so that each one gets fresh elements to animate. */
  count: number
}

const isInGrid = ({ col, row }: Cell) =>
  col >= 0 && col < SIZE && row >= 0 && row < SIZE

const distance = (a: Cell, b: Cell) =>
  Math.abs(a.col - b.col) + Math.abs(a.row - b.row)

const farthestFrom = (cell: Cell, cells: Cell[]) =>
  cells.reduce((far, each) =>
    distance(each, cell) > distance(far, cell) ? each : far,
  )

function changeBetween(before: BoardData, after: BoardData): Change {
  const added = GRID.filter(
    (cell) => !pegAt(before, cell) && pegAt(after, cell),
  )
  const removed = GRID.filter(
    (cell) => pegAt(before, cell) && !pegAt(after, cell),
  )
  if (added.length === 1 && removed.length >= 1 && removed.length <= 2) {
    // A jump: the peg that moved is the one farther away.
    const to = added[0]
    const from = farthestFrom(to, removed)
    const taken = removed.find((cell) => !sameCell(cell, from)) ?? null
    return { moved: { from, to }, taken, returned: [] }
  }
  if (removed.length === 1 && added.length === 2) {
    // An undo: the peg flies back, and the one it took reappears.
    const from = removed[0]
    const to = farthestFrom(from, added)
    const returned = added.filter((cell) => !sameCell(cell, to))
    return { moved: { from, to }, taken: null, returned }
  }
  return { moved: null, taken: null, returned: added }
}

const name = ({ col, row }: Cell) => `row ${row + 1}, column ${col + 1}`

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

/** Rounds the plate's outer corners, so its squares look like one piece. */
function plateCorners(cell: Cell): string {
  const { col, row } = cell
  const open = (dc: number, dr: number) =>
    !isOnBoard({ col: col + dc, row }) && !isOnBoard({ col, row: row + dr })
  const round = (dc: number, dr: number) => (open(dc, dr) ? '28%' : '0')
  return [round(-1, -1), round(1, -1), round(1, 1), round(-1, 1)].join(' ')
}

interface BoardProps {
  /** Every board of this game so far; the last one is in play. */
  history: readonly BoardData[]
  picked: Cell | null
  /** Whether no jump is left, so the board takes no more moves. */
  isOver: boolean
  dispatch: (action: GameAction) => void
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  history,
  picked,
  isOver,
  dispatch,
  children,
}: BoardProps) {
  const board = history[history.length - 1]
  const readoutId = useId()
  const boardRef = useRef<HTMLDivElement>(null)
  const press = useRef<Press | null>(null)
  const [pointer, setPointer] = useState<Pointer | null>(null)
  const [isTouch, setIsTouch] = useState(false)
  const [drag, setDrag] = useState<Drag | null>(null)
  const [dropped, setDropped] = useState<{ from: Cell; to: Cell } | null>(null)
  const [motion, setMotion] = useState<Motion>({
    board,
    change: null,
    count: 0,
  })

  // A new board: work out what changed, to animate it.
  if (motion.board !== board) {
    setMotion({
      board,
      change: changeBetween(motion.board, board),
      count: motion.count + 1,
    })
  }
  const change = motion.board === board ? motion.change : null

  const cells = GRID.map((cell) => ({
    cell,
    isHole: isOnBoard(cell),
    hasPeg: pegAt(board, cell),
  }))
  const at = (cell: Cell) =>
    isInGrid(cell) ? cells[cell.row * SIZE + cell.col] : undefined

  const active = isOver ? null : picked
  const targets = active ? jumpsFrom(board, active) : []
  const isTarget = (cell: Cell) => targets.some((each) => sameCell(each, cell))

  // The hole pointed at, and the peg a jump there would take.
  const aim = isOver ? null : (drag ? drag.over : pointer?.cell) ?? null
  let taken: Cell | null = null
  if (active && aim && canJump(board, active, aim)) {
    const middle = middleOf(active, aim)
    const isCell = Number.isInteger(middle.col) && Number.isInteger(middle.row)
    if (isCell && pegAt(board, middle)) taken = middle
  }
  const cursor = pointer?.source === 'keyboard' ? pointer.cell : null

  let readout =
    'Jump a peg over a neighbor to take it off. Leave as few pegs as you can.'
  if (isOver) {
    readout = 'No jumps left.'
  } else if (active && aim && taken) {
    readout = `Jump to ${name(aim)}, taking the peg in ${name(taken)}.`
  } else if (active) {
    let how = `${isTouch ? 'Tap' : 'Click'} a lit hole, or drag the peg there.`
    if (cursor) how = 'Move to a lit hole and press Enter.'
    readout =
      targets.length === 0
        ? `Picked ${name(active)}. No hole lights up for it.`
        : `Picked ${name(active)}. ${how}`
  } else if (cursor) {
    const here = at(cursor)
    readout = here?.hasPeg
      ? `${capitalize(name(cursor))}: a peg. Press Enter to pick it.`
      : `${capitalize(name(cursor))}: an empty hole.`
  }

  function cellAt(x: number, y: number): Cell | null {
    const rect = boardRef.current?.getBoundingClientRect()
    if (!rect) return null
    const cell = {
      col: Math.floor(((x - rect.left) / rect.width) * SIZE),
      row: Math.floor(((y - rect.top) / rect.height) * SIZE),
    }
    return isInGrid(cell) ? cell : null
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    setIsTouch(event.pointerType === 'touch')
    if (event.pointerType === 'mouse' && event.button !== 0) return
    const cell = cellAt(event.clientX, event.clientY)
    if (!cell) return
    const onPeg = !isOver && at(cell)?.hasPeg === true
    press.current = {
      id: event.pointerId,
      cell,
      x: event.clientX,
      y: event.clientY,
      onPeg,
      isDragging: false,
    }
    if (onPeg) event.currentTarget.setPointerCapture(event.pointerId)
    if (pointer?.source === 'keyboard') setPointer(null)
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const cell = cellAt(event.clientX, event.clientY)
    if (event.pointerType === 'mouse') {
      setPointer((current) =>
        cell === null
          ? null
          : current?.source === 'mouse' && sameCell(current.cell, cell)
            ? current
            : { cell, source: 'mouse' },
      )
    }
    const down = press.current
    if (!down || down.id !== event.pointerId || !down.onPeg) return
    const dx = event.clientX - down.x
    const dy = event.clientY - down.y
    if (!down.isDragging && Math.hypot(dx, dy) < DRAG_START) return
    if (!down.isDragging) {
      down.isDragging = true
      dispatch({ type: 'pick', cell: down.cell })
    }
    setDrag({ from: down.cell, dx, dy, over: cell })
  }

  function handlePointerUp(event: PointerEvent<HTMLElement>) {
    const down = press.current
    if (!down || down.id !== event.pointerId) return
    press.current = null
    const cell = cellAt(event.clientX, event.clientY)
    if (down.isDragging) {
      setDrag(null)
      if (cell && !sameCell(cell, down.cell)) {
        setDropped({ from: down.cell, to: cell })
        dispatch({ type: 'jump', from: down.cell, to: cell })
      }
      return
    }
    if (cell && sameCell(cell, down.cell)) dispatch({ type: 'pick', cell })
  }

  function handlePointerCancel() {
    press.current = null
    setDrag(null)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    if (arrow) {
      const from = cursor ?? active ?? CENTER
      const step = (cell: Cell) => ({
        col: cell.col + arrow.col,
        row: cell.row + arrow.row,
      })
      let to = cursor ? step(from) : from
      // Skip the corners, which have no holes.
      while (isInGrid(to) && !at(to)?.isHole) {
        to = step(to)
      }
      setPointer({ cell: isInGrid(to) ? to : from, source: 'keyboard' })
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor) dispatch({ type: 'pick', cell: cursor })
      else setPointer({ cell: active ?? CENTER, source: 'keyboard' })
    } else if (event.key === 'Escape') {
      dispatch({ type: 'letGo' })
    } else if (event.key === 'z' && (event.ctrlKey || event.metaKey)) {
      dispatch({ type: 'undo' })
    } else {
      return
    }
    event.preventDefault()
  }

  function pegClasses(cell: Cell): string {
    const classes = ['peg']
    if (active && sameCell(active, cell)) classes.push('is-picked')
    if (taken && sameCell(taken, cell)) classes.push('is-taken')
    if (drag && sameCell(drag.from, cell)) classes.push('is-dragged')
    const moved = change?.moved
    if (moved && sameCell(moved.to, cell)) {
      const wasDropped =
        dropped &&
        sameCell(dropped.from, moved.from) &&
        sameCell(dropped.to, cell)
      classes.push(wasDropped ? 'is-dropped' : 'is-landing')
    }
    if (change?.returned.some((each) => sameCell(each, cell))) {
      classes.push('is-back')
    }
    return classes.join(' ')
  }

  function pegStyle(cell: Cell): CSSProperties | undefined {
    if (drag && sameCell(drag.from, cell)) {
      return { translate: `${drag.dx}px ${drag.dy}px` }
    }
    const moved = change?.moved
    if (moved && sameCell(moved.to, cell)) {
      return {
        '--from-col': moved.from.col - cell.col,
        '--from-row': moved.from.row - cell.row,
      } as CSSProperties
    }
    return undefined
  }

  // A cross shows on the peg a jump would take.
  const face = (
    <div className="peg-face">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M7.5 7.5l9 9m0-9-9 9" />
      </svg>
    </div>
  )

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={drag ? 'board is-dragging' : 'board'}
          role="application"
          aria-label="Peg board. Move with the arrow keys. Press Enter on a peg to pick it, then on a hole to jump there."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerCancel}
          onPointerLeave={(event) => {
            if (event.pointerType === 'mouse') setPointer(null)
          }}
          onKeyDown={handleKeyDown}
          onBlur={() =>
            setPointer((current) =>
              current?.source === 'keyboard' ? null : current,
            )
          }
        >
          {cells.map(({ cell, isHole, hasPeg }) => {
            if (!isHole) return <div key={`${cell.col},${cell.row}`} />
            const classes = ['cell']
            if (sameCell(cell, CENTER)) classes.push('is-center')
            if (isTarget(cell)) classes.push('is-target')
            if (aim && sameCell(aim, cell)) classes.push('is-aim')
            if (cursor && sameCell(cursor, cell)) classes.push('is-cursor')
            const wasTaken = change?.taken && sameCell(change.taken, cell)
            return (
              <div
                key={`${cell.col},${cell.row}`}
                className={classes.join(' ')}
                style={
                  { '--plate-corners': plateCorners(cell) } as CSSProperties
                }
              >
                <div className="hole" />
                {wasTaken && (
                  <div key={`gone-${motion.count}`} className="peg is-gone">
                    {face}
                  </div>
                )}
                {hasPeg && (
                  <div className={pegClasses(cell)} style={pegStyle(cell)}>
                    {face}
                  </div>
                )}
              </div>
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
}
