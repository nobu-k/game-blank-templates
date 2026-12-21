import { useId, useRef, useState } from 'react'
import type {
  CSSProperties,
  KeyboardEvent,
  PointerEvent,
  ReactNode,
  RefObject,
} from 'react'
import { forwardDirections, isDarkSquare } from './game.ts'
import { CELLS, isOnBoard, sameCell, squareAt } from './gameState.ts'
import type { GameAction } from './gameState.ts'
import { SIZE } from './types.ts'
import type {
  Board as BoardData,
  Cell,
  Direction,
  LastMove,
  Move,
  Piece,
  Player,
} from './types.ts'

const ARROWS: Record<string, Direction> = {
  ArrowLeft: { col: -1, row: 0 },
  ArrowRight: { col: 1, row: 0 },
  ArrowUp: { col: 0, row: -1 },
  ArrowDown: { col: 0, row: 1 },
}

/** How far a piece moves under the pointer before it counts as dragged. */
const DRAG_START = 6

/** Where the keyboard cursor starts when no piece can move. */
const CORNER: Cell = { col: 0, row: SIZE - 1 }

/** A crown, drawn on kings in the 24 × 24 box of a piece. */
const CROWN = 'M8.6 13.3 8 8.3l2.3 2.1L12 7.5l1.7 2.9 2.3-2.1-.6 5z'

/**
 * Yellow plays solid pieces and blue plays rings, so the two differ in
 * shape, not only in color. A king stands on a second piece and wears a
 * crown.
 */
export function PieceShape({
  piece,
  className,
}: {
  piece: Piece
  className?: string
}) {
  const { player, isKing } = piece
  const classes = ['piece-shape', `piece-${player}`]
  if (className) classes.push(className)
  const top = isKing ? 10.5 : 12
  const body = (cy: number) =>
    player === 'yellow'
      ? `M12 ${cy - 10}a10 10 0 1 0 0 20a10 10 0 1 0 0-20z`
      : `M12 ${cy - 10}a10 10 0 1 0 0 20a10 10 0 1 0 0-20zm0 4.6a5.4 5.4 0 1 1 0 10.8a5.4 5.4 0 1 1 0-10.8z`
  return (
    <svg className={classes.join(' ')} viewBox="0 0 24 24" aria-hidden="true">
      {isKing && <path className="piece-base" d={body(13.5)} />}
      <path className="piece-body" d={body(top)} />
      {player === 'yellow' && (
        <circle className="piece-groove" cx="12" cy={top} r="6.4" />
      )}
      {isKing && (
        <path
          className="piece-crown"
          d={CROWN}
          transform={`translate(0 ${top - 10.5})`}
        />
      )}
    </svg>
  )
}

/** Places an arrow at the corner of a square, pointing in `direction`. */
function directionStyle(direction: Direction | undefined): CSSProperties {
  const col = Math.sign(Number(direction?.col) || 0)
  const row = Math.sign(Number(direction?.row) || 0)
  const angle = (Math.atan2(row, col) * 180) / Math.PI + 90
  return {
    '--dir-col': col,
    '--dir-row': row,
    '--dir-angle': `${angle}deg`,
  } as CSSProperties
}

const name = ({ col, row }: Cell) => `row ${row + 1}, column ${col + 1}`

const capitalize = (text: string) => text[0].toUpperCase() + text.slice(1)

const pieceName = ({ player, isKing }: Piece) =>
  `a ${player} ${isKing ? 'king' : 'piece'}`

/** A finger or mouse button that is down on the board. */
interface Press {
  id: number
  cell: Cell
  x: number
  y: number
  /** Whether it went down on a piece that may be dragged. */
  onPiece: boolean
  isDragging: boolean
}

interface Drag {
  from: Cell
  dx: number
  dy: number
  /** The cell under the pointer. */
  over: Cell | null
}

interface BoardProps {
  board: BoardData
  /** Whose pieces clicks move now, or null while clicks do nothing. */
  turn: Player | null
  /** The moves `turn` may make. */
  moves: readonly Move[]
  picked: Cell | null
  /** The piece that must keep jumping, if any. */
  chain: Cell | null
  lastMove: LastMove | null
  /** The computer is about to move. */
  isWaiting: boolean
  /** What has just happened, for the line under the board. */
  news: string
  /** What to do now, for the line under the board. */
  prompt: string
  dispatch: (action: GameAction) => void
  /** The board itself, which takes the keys. */
  boardRef: RefObject<HTMLDivElement | null>
  /** Shown on top of the board. */
  children?: ReactNode
}

export function Board({
  board,
  turn,
  moves,
  picked,
  chain,
  lastMove,
  isWaiting,
  news,
  prompt,
  dispatch,
  boardRef,
  children,
}: BoardProps) {
  const readoutId = useId()
  const press = useRef<Press | null>(null)
  // The square picked with the keyboard, or null while the mouse or a finger
  // is used.
  const [cursor, setCursor] = useState<Cell | null>(null)
  // The square under the mouse.
  const [hover, setHover] = useState<Cell | null>(null)
  const [isTouch, setIsTouch] = useState(false)
  const [drag, setDrag] = useState<Drag | null>(null)
  // The last move made by dragging, which needs no slide to get there.
  const [dropped, setDropped] = useState<{ from: Cell; to: Cell } | null>(
    null,
  )

  const active = turn === null ? null : picked
  const activePiece = active ? squareAt(board, active) : null
  const targets = active
    ? moves.filter((move) => sameCell(move.from, active))
    : []
  const directions = activePiece ? forwardDirections(activePiece) : []
  const canMove = (cell: Cell) =>
    moves.some((move) => sameCell(move.from, cell))
  const isMine = (cell: Cell) =>
    turn !== null &&
    squareAt(board, cell)?.player === turn &&
    (chain === null || sameCell(chain, cell))

  // The square aimed at, and the move that would go there.
  const aim = turn === null ? null : (drag ? drag.over : (cursor ?? hover))
  const aimed = aim
    ? targets.find((move) => sameCell(move.to, aim))
    : undefined
  const taken = aimed?.captured ?? null

  function describe(): string {
    const pick = isTouch ? 'Tap' : 'Click'
    if (cursor !== null) {
      const where = capitalize(name(cursor))
      if (aimed) {
        return aimed.captured
          ? `${where}: jump here, taking the piece on ${name(aimed.captured)}. `
          : `${where}: move here. `
      }
      const piece = squareAt(board, cursor)
      if (piece === null) return `${where}: empty. `
      return `${where}: ${pieceName(piece)}. `
    }
    if (active === null || activePiece === null) return ''
    if (aimed) {
      return aimed.captured
        ? `Jump to ${name(aimed.to)}, taking the piece on ${name(aimed.captured)}. `
        : `Move to ${name(aimed.to)}. `
    }
    if (targets.length === 0) return 'This piece can’t move now. '
    if (chain !== null) return ''
    return `${pick} a marked square, or drag the piece there. `
  }

  function cellAt(x: number, y: number): Cell | null {
    const rect = boardRef.current?.getBoundingClientRect()
    if (!rect) return null
    const cell = {
      col: Math.floor(((x - rect.left) / rect.width) * SIZE),
      row: Math.floor(((y - rect.top) / rect.height) * SIZE),
    }
    return isOnBoard(cell) ? cell : null
  }

  function handlePointerDown(event: PointerEvent<HTMLElement>) {
    setIsTouch(event.pointerType === 'touch')
    if (event.pointerType === 'mouse' && event.button !== 0) return
    const cell = cellAt(event.clientX, event.clientY)
    if (!cell) return
    const onPiece = isMine(cell) && canMove(cell)
    press.current = {
      id: event.pointerId,
      cell,
      x: event.clientX,
      y: event.clientY,
      onPiece,
      isDragging: false,
    }
    if (onPiece) event.currentTarget.setPointerCapture(event.pointerId)
    if (cursor !== null) setCursor(null)
  }

  function handlePointerMove(event: PointerEvent<HTMLElement>) {
    const cell = cellAt(event.clientX, event.clientY)
    if (event.pointerType === 'mouse') {
      setHover((current) =>
        cell === null
          ? null
          : current !== null && sameCell(current, cell)
            ? current
            : cell,
      )
      if (cursor !== null) setCursor(null)
    }
    const down = press.current
    if (!down || down.id !== event.pointerId || !down.onPiece) return
    const dx = event.clientX - down.x
    const dy = event.clientY - down.y
    if (!down.isDragging && Math.hypot(dx, dy) < DRAG_START) return
    if (!down.isDragging) {
      down.isDragging = true
      if (!picked || !sameCell(picked, down.cell)) {
        dispatch({ type: 'pick', cell: down.cell })
      }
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
        dispatch({ type: 'drop', from: down.cell, to: cell })
      }
      return
    }
    if (cell && sameCell(cell, down.cell)) {
      setDropped(null)
      dispatch({ type: 'pick', cell })
    }
  }

  function handlePointerCancel() {
    press.current = null
    setDrag(null)
  }

  function handleKeyDown(event: KeyboardEvent<HTMLElement>) {
    const arrow = ARROWS[event.key]
    const start = () => active ?? moves[0]?.from ?? CORNER
    if (arrow) {
      if (cursor === null) {
        setCursor(start())
      } else {
        const col = cursor.col + arrow.col
        const row = cursor.row + arrow.row
        if (isOnBoard({ col, row })) setCursor({ col, row })
      }
    } else if (event.key === 'Enter' || event.key === ' ') {
      if (cursor === null) {
        setCursor(start())
      } else {
        setDropped(null)
        dispatch({ type: 'pick', cell: cursor })
      }
    } else if (event.key === 'Escape') {
      dispatch({ type: 'letGo' })
    } else {
      return
    }
    event.preventDefault()
  }

  /** How the piece on `cell` gets there, if it has just moved. */
  function arrival(cell: Cell): { className: string; style?: CSSProperties } {
    if (lastMove === null || !sameCell(lastMove.move.to, cell)) {
      return { className: '' }
    }
    const { from, captured } = lastMove.move
    const crowned = lastMove.crowned ? ' is-crowned' : ''
    if (dropped && sameCell(dropped.from, from) && sameCell(dropped.to, cell)) {
      return { className: `is-dropped${crowned}` }
    }
    return {
      className: `${captured ? 'is-hopping' : 'is-sliding'}${crowned}`,
      style: {
        '--from-col': from.col - cell.col,
        '--from-row': from.row - cell.row,
      } as CSSProperties,
    }
  }

  const classes = ['board']
  if (turn !== null) classes.push('is-playable')
  if (isWaiting) classes.push('is-waiting')
  if (drag) classes.push('is-dragging')
  if (cursor !== null) classes.push('is-keyboard')

  return (
    <div className="play-area">
      <div className="board-frame">
        <div
          ref={boardRef}
          className={classes.join(' ')}
          role="application"
          aria-label="Checkers board, 8 by 8 squares. Move with the arrow keys. Press Enter on a piece to pick it up, then on a square to move it there. Escape puts it down."
          aria-describedby={readoutId}
          tabIndex={0}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerCancel}
          onPointerLeave={(event) => {
            if (event.pointerType === 'mouse') setHover(null)
          }}
          onKeyDown={handleKeyDown}
          onBlur={() => setCursor(null)}
        >
          {CELLS.map((cell) => {
            const piece = squareAt(board, cell)
            const target = targets.find((move) => sameCell(move.to, cell))
            const squareClasses = [
              'square',
              isDarkSquare(cell) ? 'is-dark' : 'is-light',
            ]
            if (target) squareClasses.push('is-target')
            if (aimed && sameCell(aimed.to, cell)) squareClasses.push('is-aim')
            if (
              lastMove &&
              (sameCell(lastMove.move.from, cell) ||
                sameCell(lastMove.move.to, cell))
            ) {
              squareClasses.push('is-last')
            }
            if (cursor !== null && sameCell(cursor, cell)) {
              squareClasses.push('is-cursor')
            }

            const pieceClasses = ['piece']
            const isActive = active !== null && sameCell(active, cell)
            if (isActive) pieceClasses.push('is-picked')
            if (piece && piece.player === turn && canMove(cell) && !isActive) {
              pieceClasses.push('can-move')
            }
            if (taken && sameCell(taken, cell)) pieceClasses.push('is-taken')
            const { className, style } = arrival(cell)
            if (className) pieceClasses.push(className)
            let pieceStyle = style
            if (drag && sameCell(drag.from, cell)) {
              pieceClasses.push('is-dragged')
              pieceStyle = { translate: `${drag.dx}px ${drag.dy}px` }
            }

            // The piece a jump just took, fading out where it was.
            const gone =
              lastMove?.taken &&
              lastMove.move.captured &&
              sameCell(lastMove.move.captured, cell) &&
              piece === null
                ? lastMove.taken
                : null

            return (
              <div
                key={`${cell.col},${cell.row}`}
                className={squareClasses.join(' ')}
              >
                {target && <span className="target" />}
                {gone && (
                  <div
                    key={`gone-${lastMove?.count}`}
                    className="piece is-gone"
                  >
                    <PieceShape piece={gone} />
                  </div>
                )}
                {piece && (
                  <div
                    key="piece"
                    className={pieceClasses.join(' ')}
                    style={pieceStyle}
                  >
                    <PieceShape piece={piece} />
                    {isActive &&
                      Array.isArray(directions) &&
                      directions.map((direction, index) => (
                        <span
                          key={index}
                          className="direction"
                          style={directionStyle(direction)}
                        />
                      ))}
                    <svg
                      className="taken-mark"
                      viewBox="0 0 24 24"
                      aria-hidden="true"
                    >
                      <path d="M7.5 7.5l9 9m0-9-9 9" />
                    </svg>
                  </div>
                )}
              </div>
            )
          })}
        </div>
        {children}
      </div>
      <p className="readout" id={readoutId} role="status">
        {describe() || news}
        {prompt}
      </p>
    </div>
  )
}
